use std::fmt;

use serde::{Serialize, Deserialize};

/// A calendar configured on the j-lawyer server, as returned by
/// [`JLC::calendars_list`](crate::JLC::calendars_list).
///
/// Corresponds to the API's calendar object (`background`, `cloudHost`,
/// `cloudPath`, `cloudPort`, `cloudSsl`, `displayName`, `eventType`, `href`,
/// `id`). The `cloud*` fields describe an optional synchronisation with an
/// external (CalDAV) server.
///
/// The [`Display`](fmt::Display) implementation renders a German,
/// multi-line summary intended for end users:
///
/// ```text
/// Hintergrundfarbe:    #CCCCCC
/// Host für die Cloud:  cloud.example.com
/// Pfad auf dem Host:   /remote.php/dav/calendars/kanzlei/fristen/
/// Port auf dem Host:   443
/// SSL-Verschlüsselung: ja
/// Anzeigename:         Fristen
/// Ereignistyp:         Fristen
/// Link:                https://cloud.example.com/remote.php/dav/calendars/kanzlei/fristen/
/// ID:                  cal-1
/// ```
///
/// The background colour is sent by the server as a Java ARGB `int` (as
/// returned by `java.awt.Color::getRGB`) and shown as `#RRGGBB`; the alpha
/// channel is ignored, as in the j-lawyer client. The lines
/// `Host für die Cloud`, `Pfad auf dem Host` and `Link` are omitted if the
/// respective value is missing.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    background: i32,
    cloud_host: Option<String>,
    cloud_path: Option<String>,
    cloud_port: u16,
    cloud_ssl: bool,
    display_name: String,
    event_type: EventType,
    href: Option<String>,
    id: String
}

/// The kind of entries a [`Calendar`] holds.
///
/// Serialized as the API's `eventType` strings `FOLLOWUP`, `RESPITE` and
/// `EVENT`. Any other value makes deserialization fail.
///
/// The [`Display`](fmt::Display) implementation renders the German plural
/// used for calendar types in j-lawyer: `Wiedervorlagen`, `Fristen` or
/// `Termine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum EventType {
    /// Follow-ups (*Wiedervorlagen*), API value `FOLLOWUP`.
    Followup,
    /// Deadlines (*Fristen*), API value `RESPITE`.
    Respite,
    /// Appointments (*Termine*), API value `EVENT`.
    Event,
}

impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            EventType::Followup => "Wiedervorlagen",
            EventType::Respite => "Fristen",
            EventType::Event => "Termine",
        })
    }
}

impl fmt::Display for Calendar {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // j-lawyer stores Java ARGB ints (Color.getRGB()) and ignores the
        // alpha channel when displaying them, so only RGB is shown.
        writeln!(f, "Hintergrundfarbe:    #{:06X}", self.background as u32 & 0xFF_FFFF)?;
        if let Some(ref cloud_host) = self.cloud_host {
            writeln!(f, "Host für die Cloud:  {}", cloud_host)?;
        }
        if let Some(ref cloud_path) = self.cloud_path {
            writeln!(f, "Pfad auf dem Host:   {}", cloud_path)?;
        }
        writeln!(f, "Port auf dem Host:   {}", self.cloud_port)?;
        writeln!(f, "SSL-Verschlüsselung: {}", if self.cloud_ssl { "ja" } else { "nein" })?;
        writeln!(f, "Anzeigename:         {}", self.display_name)?;
        writeln!(f, "Ereignistyp:         {}", self.event_type)?;
        if let Some(ref href) = self.href {
            writeln!(f, "Link:                {}", href)?;
        }
        write!(f, "ID:                  {}", self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = r#"{
        "background": -3355444,
        "cloudHost": "cloud.example.com",
        "cloudPath": "/remote.php/dav/calendars/kanzlei/fristen/",
        "cloudPort": 443,
        "cloudSsl": true,
        "displayName": "Fristen",
        "eventType": "RESPITE",
        "href": "https://cloud.example.com/remote.php/dav/calendars/kanzlei/fristen/",
        "id": "cal-1"
    }"#;

    fn parse(json: &str) -> Calendar {
        serde_json::from_str(json).expect("valid calendar JSON")
    }

    /// Calendar without cloud synchronisation: optional fields are `null`.
    fn local() -> String {
        FULL.replace(r#""cloud.example.com""#, "null")
            .replace(r#""/remote.php/dav/calendars/kanzlei/fristen/""#, "null")
            .replace(r#""https://cloud.example.com/remote.php/dav/calendars/kanzlei/fristen/""#, "null")
    }

    #[test]
    fn deserializes_all_fields() {
        let cal = parse(FULL);
        assert_eq!(cal.background, -3355444);
        assert_eq!(cal.cloud_host.as_deref(), Some("cloud.example.com"));
        assert_eq!(cal.cloud_path.as_deref(), Some("/remote.php/dav/calendars/kanzlei/fristen/"));
        assert_eq!(cal.cloud_port, 443);
        assert!(cal.cloud_ssl);
        assert_eq!(cal.display_name, "Fristen");
        assert_eq!(cal.event_type, EventType::Respite);
        assert_eq!(
            cal.href.as_deref(),
            Some("https://cloud.example.com/remote.php/dav/calendars/kanzlei/fristen/")
        );
        assert_eq!(cal.id, "cal-1");
    }

    #[test]
    fn optional_fields_null() {
        let cal = parse(&local());
        assert_eq!(cal.cloud_host, None);
        assert_eq!(cal.cloud_path, None);
        assert_eq!(cal.href, None);
    }

    #[test]
    fn optional_fields_missing() {
        let json = FULL
            .replace(r#""cloudHost": "cloud.example.com","#, "")
            .replace(r#""cloudPath": "/remote.php/dav/calendars/kanzlei/fristen/","#, "")
            .replace(r#""href": "https://cloud.example.com/remote.php/dav/calendars/kanzlei/fristen/","#, "");
        let cal = parse(&json);
        assert_eq!(cal.cloud_host, None);
        assert_eq!(cal.cloud_path, None);
        assert_eq!(cal.href, None);
    }

    #[test]
    fn rejects_missing_required_field() {
        let json = FULL.replace(r#""displayName": "Fristen","#, "");
        assert!(serde_json::from_str::<Calendar>(&json).is_err());
    }

    /// Documents current behaviour: `cloudPort` is required, so a calendar
    /// without cloud synchronisation must still send a port (e.g. `0`).
    #[test]
    fn rejects_null_cloud_port() {
        let json = FULL.replace(r#""cloudPort": 443"#, r#""cloudPort": null"#);
        assert!(serde_json::from_str::<Calendar>(&json).is_err());
    }

    #[test]
    fn rejects_out_of_range_cloud_port() {
        for port in ["65536", "-1"] {
            let json = FULL.replace(r#""cloudPort": 443"#, &format!(r#""cloudPort": {port}"#));
            assert!(serde_json::from_str::<Calendar>(&json).is_err(), "port {port} accepted");
        }
    }

    /// `background` covers the full Java `int` range (ARGB colours with
    /// alpha 0xFF are negative).
    #[test]
    fn background_accepts_i32_range() {
        for value in [i32::MIN, -1, 0, i32::MAX] {
            let json = FULL.replace("-3355444", &value.to_string());
            assert_eq!(parse(&json).background, value);
        }
        let too_big = FULL.replace("-3355444", "2147483648");
        assert!(serde_json::from_str::<Calendar>(&too_big).is_err());
    }

    #[test]
    fn serializes_with_api_field_names() {
        let json = serde_json::to_string(&parse(FULL)).unwrap();
        for key in [
            "background", "cloudHost", "cloudPath", "cloudPort", "cloudSsl",
            "displayName", "eventType", "href", "id",
        ] {
            assert!(json.contains(&format!(r#""{key}":"#)), "missing key {key} in {json}");
        }
        let again = parse(&json);
        assert_eq!(again.id, "cal-1");
    }

    #[test]
    fn display_all_fields() {
        let text = parse(FULL).to_string();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 9);
        assert_eq!(lines[0], "Hintergrundfarbe:    #CCCCCC");
        assert_eq!(lines[1], "Host für die Cloud:  cloud.example.com");
        assert_eq!(lines[2], "Pfad auf dem Host:   /remote.php/dav/calendars/kanzlei/fristen/");
        assert_eq!(lines[3], "Port auf dem Host:   443");
        assert_eq!(lines[4], "SSL-Verschlüsselung: ja");
        assert_eq!(lines[5], "Anzeigename:         Fristen");
        assert_eq!(lines[6], "Ereignistyp:         Fristen");
        assert_eq!(lines[7], "Link:                https://cloud.example.com/remote.php/dav/calendars/kanzlei/fristen/");
        assert_eq!(lines[8], "ID:                  cal-1");
    }

    #[test]
    fn display_port_line() {
        let text = parse(FULL).to_string();
        assert!(text.contains("Port auf dem Host:   443\n"), "{text}");
    }

    /// Only the RGB part is shown, with leading zeros, whatever the alpha
    /// channel holds.
    #[test]
    fn display_background_as_rgb_hex() {
        for (value, expected) in [
            (-3355444, "#CCCCCC"),   // 0xFFCCCCCC, typical Color.getRGB()
            (-16777216, "#000000"),  // 0xFF000000, opaque black
            (-1, "#FFFFFF"),         // 0xFFFFFFFF, opaque white
            (0x00_12_34_56, "#123456"), // alpha 0
            (0x0A_0B_0C, "#0A0B0C"),    // leading zeros kept
            (0x7F_FF_00_00, "#FF0000"), // semi-transparent red
        ] {
            let json = FULL.replace("-3355444", &value.to_string());
            let text = parse(&json).to_string();
            let first = text.lines().next().unwrap();
            assert_eq!(first, format!("Hintergrundfarbe:    {expected}"), "value {value}");
        }
    }

    const EVENT_TYPES: [(EventType, &str, &str); 3] = [
        (EventType::Followup, "FOLLOWUP", "Wiedervorlagen"),
        (EventType::Respite, "RESPITE", "Fristen"),
        (EventType::Event, "EVENT", "Termine"),
    ];

    #[test]
    fn event_type_deserializes_api_values() {
        for (event_type, api, _) in EVENT_TYPES {
            let parsed: EventType = serde_json::from_str(&format!(r#""{api}""#)).unwrap();
            assert_eq!(parsed, event_type);
        }
    }

    #[test]
    fn event_type_serializes_api_values() {
        for (event_type, api, _) in EVENT_TYPES {
            assert_eq!(serde_json::to_string(&event_type).unwrap(), format!(r#""{api}""#));
        }
    }

    #[test]
    fn event_type_display_is_german_plural() {
        for (event_type, _, german) in EVENT_TYPES {
            assert_eq!(event_type.to_string(), german);
        }
    }

    /// Unknown, lower-case or missing values make the whole calendar fail.
    #[test]
    fn rejects_invalid_event_type() {
        for value in [r#""TODO""#, r#""respite""#, r#""""#, "null", "1"] {
            let json = FULL.replace(r#""RESPITE""#, value);
            assert!(serde_json::from_str::<Calendar>(&json).is_err(), "accepted {value}");
        }
    }

    #[test]
    fn display_shows_each_event_type() {
        for (_, api, german) in EVENT_TYPES {
            let json = FULL.replace("RESPITE", api);
            assert!(
                parse(&json).to_string().contains(&format!("Ereignistyp:         {german}\n")),
                "{api}"
            );
        }
    }

    #[test]
    fn display_ssl_without_encryption() {
        let json = FULL.replace(r#""cloudSsl": true"#, r#""cloudSsl": false"#);
        assert!(parse(&json).to_string().contains("SSL-Verschlüsselung: nein\n"));
    }

    #[test]
    fn display_omits_missing_optional_fields() {
        let text = parse(&local()).to_string();
        assert!(!text.contains("Host für die Cloud"));
        assert!(!text.contains("Pfad auf dem Host"));
        assert!(!text.contains("Link:"));
        assert_eq!(text.lines().count(), 6);
        assert!(text.ends_with("ID:                  cal-1"));
    }
}