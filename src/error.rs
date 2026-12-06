use thiserror::Error;

use reqwest::StatusCode;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Anfrage an den j-lawyer-Server fehlgeschlagen")]
    Http(#[source] reqwest::Error),

    #[error("Der j-lawyer-Server hat mit Statuscode {} geantwortet{}", .0.as_u16(), status_hint(*.0))]
    Status(StatusCode),

    #[error("Antwort des j-lawyer-Servers konnte nicht verarbeitet werden")]
    Json(#[source] reqwest::Error)
}

/// A short German explanation for common status codes, or `""`.
fn status_hint(status: StatusCode) -> &'static str {
    match status {
        StatusCode::UNAUTHORIZED => " (Benutzername oder Passwort falsch)",
        StatusCode::FORBIDDEN => " (keine Berechtigung)",
        StatusCode::NOT_FOUND => " (Adresse nicht gefunden)",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_message_with_hint() {
        assert_eq!(
            Error::Status(StatusCode::UNAUTHORIZED).to_string(),
            "Der j-lawyer-Server hat mit Statuscode 401 geantwortet (Benutzername oder Passwort falsch)"
        );
        assert_eq!(
            Error::Status(StatusCode::FORBIDDEN).to_string(),
            "Der j-lawyer-Server hat mit Statuscode 403 geantwortet (keine Berechtigung)"
        );
        assert_eq!(
            Error::Status(StatusCode::NOT_FOUND).to_string(),
            "Der j-lawyer-Server hat mit Statuscode 404 geantwortet (Adresse nicht gefunden)"
        );
    }

    #[test]
    fn status_message_without_hint() {
        assert_eq!(
            Error::Status(StatusCode::INTERNAL_SERVER_ERROR).to_string(),
            "Der j-lawyer-Server hat mit Statuscode 500 geantwortet"
        );
    }
}