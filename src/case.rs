use std::fmt;

use serde::{Serialize, Deserialize};
use jiff::ZonedDateTime;

/// Overview data of a case (*Akte*), as returned by
/// [`JLC::cases_list`](crate::JLC::cases_list).
///
/// Corresponds to the API's case overview object (`dateChanged`,
/// `externalId`, `fileNumber`, `id`, `name`, `reason`).
///
/// The [`Display`](fmt::Display) implementation renders a German,
/// multi-line summary intended for end users:
///
/// ```text
/// Kurzrubrum:   Müller ./. Schmidt
/// wegen:        Kaufvertrag
/// Aktenzeichen: 00012/26
/// ID:           abc123
/// Externe ID:   EXT-1
/// Geändert am:  2026-03-01T10:15:30+01:00[Europe/Berlin]
/// ```
///
/// The lines `wegen`, `Externe ID` and `Geändert am` are omitted if the
/// respective value is missing. The server sends a reason entered as empty
/// text as `""`, which is shown as an empty `wegen` line.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    date_changed: Option<ZonedDateTime>,
    external_id: Option<String>,
    file_number: String,
    id: String,
    name: String,
    reason: Option<String>
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Kurzrubrum:   {}", self.name)?;
        if let Some(ref reason) = self.reason {
            writeln!(f, "wegen:        {}", reason)?;
        }
        writeln!(f, "Aktenzeichen: {}", self.file_number)?;
        // The last line has no trailing newline. As the lines after `ID`
        // are optional, they start with the newline instead.
        write!(f, "ID:           {}", self.id)?;
        if let Some(ref external_id) = self.external_id {
            write!(f, "\nExterne ID:   {}", external_id)?;
        }
        if let Some(ref date_changed) = self.date_changed {
            write!(f, "\nGeändert am:  {}", date_changed)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = r#"{
        "dateChanged": "2026-03-01T10:15:30+01:00[Europe/Berlin]",
        "externalId": "EXT-1",
        "fileNumber": "00012/26",
        "id": "abc123",
        "name": "Müller ./. Schmidt",
        "reason": "Kaufvertrag"
    }"#;

    fn parse(json: &str) -> Case {
        serde_json::from_str(json).expect("valid case JSON")
    }

    #[test]
    fn deserializes_all_fields() {
        let case = parse(FULL);
        assert_eq!(case.id, "abc123");
        assert_eq!(case.file_number, "00012/26");
        assert_eq!(case.name, "Müller ./. Schmidt");
        assert_eq!(case.reason.as_deref(), Some("Kaufvertrag"));
        assert_eq!(case.external_id.as_deref(), Some("EXT-1"));
        assert_eq!(case.date_changed.as_ref().map(|d| d.year()), Some(2026));
    }

    #[test]
    fn external_id_null_or_missing() {
        let with_null = FULL.replace(r#""EXT-1""#, "null");
        assert_eq!(parse(&with_null).external_id, None);

        let missing = FULL.replace(r#""externalId": "EXT-1","#, "");
        assert_eq!(parse(&missing).external_id, None);
    }

    /// The server sends `externalId` (from the Java getter
    /// `getExternalId`); the spelling `externalID` must not be picked up.
    #[test]
    fn ignores_external_id_with_wrong_case() {
        let json = FULL.replace(r#""externalId""#, r#""externalID""#);
        assert_eq!(parse(&json).external_id, None);
    }

    /// A list entry exactly as returned by a j-lawyer test server
    /// (`GET /v1/cases/list`); `null` values are omitted by the server.
    #[test]
    fn parses_real_server_response() {
        let json = r#"[
            {"dateChanged":"2026-12-12T22:54:05Z[UTC]","fileNumber":"00002/26","id":"6c76a83ac0a8b2227cad910ec551c546","name":"balroq","reason":""},
            {"dateChanged":"2026-12-13T20:13:30Z[UTC]","externalId":"EXT-TEST-1","fileNumber":"00003/26","id":"7109fd4ac0a8b222044cab61292e50b6","name":"Testakte externe ID","reason":"API-Test"}
        ]"#;
        let cases: Vec<Case> = serde_json::from_str(json).expect("valid list");
        assert_eq!(cases[0].external_id, None);
        assert_eq!(cases[0].reason.as_deref(), Some(""));
        assert_eq!(cases[1].external_id.as_deref(), Some("EXT-TEST-1"));
        assert!(cases[1].to_string().contains("Externe ID:   EXT-TEST-1\n"));
    }

    #[test]
    fn accepts_utc_annotation() {
        let json = FULL.replace("+01:00[Europe/Berlin]", "Z[UTC]");
        parse(&json);
    }

    /// Documents current behaviour: a timestamp without `[zone]` annotation
    /// (e.g. plain RFC 3339) is rejected by `ZonedDateTime`.
    #[test]
    fn rejects_rfc3339_without_zone_annotation() {
        let json = FULL.replace("+01:00[Europe/Berlin]", "+01:00");
        assert!(serde_json::from_str::<Case>(&json).is_err());
    }

    #[test]
    fn rejects_missing_required_field() {
        let json = FULL.replace(r#""fileNumber": "00012/26","#, "");
        assert!(serde_json::from_str::<Case>(&json).is_err());
    }

    #[test]
    fn reason_null_or_missing() {
        let with_null = FULL.replace(r#""Kaufvertrag""#, "null");
        assert_eq!(parse(&with_null).reason, None);

        let missing = FULL.replace(r#""reason": "Kaufvertrag""#, "")
            .replace(r#""name": "Müller ./. Schmidt","#, r#""name": "Müller ./. Schmidt""#);
        assert_eq!(parse(&missing).reason, None);
    }

    #[test]
    fn date_changed_null_or_missing() {
        let with_null = FULL.replace(r#""2026-03-01T10:15:30+01:00[Europe/Berlin]""#, "null");
        assert!(parse(&with_null).date_changed.is_none());

        let missing = FULL.replace(r#""dateChanged": "2026-03-01T10:15:30+01:00[Europe/Berlin]","#, "");
        assert!(parse(&missing).date_changed.is_none());
    }

    /// An invalid timestamp is still an error, not silently `None`.
    #[test]
    fn rejects_invalid_date_changed() {
        let json = FULL.replace("2026-03-01T10:15:30+01:00[Europe/Berlin]", "gestern");
        assert!(serde_json::from_str::<Case>(&json).is_err());
    }

    #[test]
    fn serializes_with_api_field_names() {
        let json = serde_json::to_string(&parse(FULL)).unwrap();
        assert!(json.contains(r#""externalId":"EXT-1""#));
        assert!(json.contains(r#""fileNumber":"00012/26""#));
        assert!(json.contains(r#""dateChanged":"#));
        let again = parse(&json);
        assert_eq!(again.id, "abc123");
    }

    #[test]
    fn display_with_external_id() {
        let expected = "\
Kurzrubrum:   Müller ./. Schmidt
wegen:        Kaufvertrag
Aktenzeichen: 00012/26
ID:           abc123
Externe ID:   EXT-1
Geändert am:  2026-03-01T10:15:30+01:00[Europe/Berlin]";
        assert_eq!(parse(FULL).to_string(), expected);
    }

    #[test]
    fn display_without_external_id() {
        let json = FULL.replace(r#""EXT-1""#, "null");
        let expected = "\
Kurzrubrum:   Müller ./. Schmidt
wegen:        Kaufvertrag
Aktenzeichen: 00012/26
ID:           abc123
Geändert am:  2026-03-01T10:15:30+01:00[Europe/Berlin]";
        assert_eq!(parse(&json).to_string(), expected);
    }

    #[test]
    fn display_without_reason() {
        let json = FULL.replace(r#""Kaufvertrag""#, "null");
        let text = parse(&json).to_string();
        assert!(!text.contains("wegen"));
        assert!(text.contains("Kurzrubrum:   Müller ./. Schmidt\nAktenzeichen: 00012/26\n"));
    }

    /// An empty reason (as stored by the j-lawyer client) keeps its line.
    #[test]
    fn display_with_empty_reason() {
        let json = FULL.replace(r#""Kaufvertrag""#, r#""""#);
        assert!(parse(&json).to_string().contains("\nwegen:        \n"));
    }

    /// Without date the output ends with the `Externe ID` line, without a
    /// trailing newline.
    #[test]
    fn display_without_date_changed() {
        let json = FULL.replace(r#""2026-03-01T10:15:30+01:00[Europe/Berlin]""#, "null");
        let text = parse(&json).to_string();
        assert!(!text.contains("Geändert am"));
        assert!(text.ends_with("Externe ID:   EXT-1"));
    }

    /// Only required fields: the output ends with the `ID` line.
    #[test]
    fn display_minimal() {
        let json = r#"{"fileNumber":"00012/26","id":"abc123","name":"Müller ./. Schmidt"}"#;
        let expected = "\
Kurzrubrum:   Müller ./. Schmidt
Aktenzeichen: 00012/26
ID:           abc123";
        assert_eq!(parse(json).to_string(), expected);
    }

    #[test]
    fn serializes_missing_values_as_null() {
        let json = r#"{"fileNumber":"00012/26","id":"abc123","name":"Müller ./. Schmidt"}"#;
        let out = serde_json::to_string(&parse(json)).unwrap();
        assert!(out.contains(r#""reason":null"#));
        assert!(out.contains(r#""dateChanged":null"#));
        assert!(parse(&out).reason.is_none());
    }
}