use thiserror::Error;

use reqwest::StatusCode;

/// Errors returned by the API methods of [`JLC`](crate::JLC).
///
/// The [`Display`](std::fmt::Display) messages are in German, since they
/// may be shown to end users. The underlying [`reqwest::Error`] of `Http`
/// and `Json` (in English) is available via
/// [`std::error::Error::source`].
#[derive(Debug, Error)]
pub enum Error {
    /// The request could not be sent or no response was received,
    /// e.g. because the server is unreachable, TLS failed or the
    /// connection timed out.
    ///
    /// Message: `Anfrage an den j-lawyer-Server fehlgeschlagen`
    #[error("Anfrage an den j-lawyer-Server fehlgeschlagen")]
    Http(#[source] reqwest::Error),

    /// The server answered with a non-success status code,
    /// e.g. `401 Unauthorized` for wrong credentials or `404 Not Found`.
    ///
    /// Message, e.g.:
    /// `Der j-lawyer-Server hat mit Statuscode 401 geantwortet (Benutzername oder Passwort falsch)`.
    /// The hint in parentheses is added for 401, 403 and 404 only.
    #[error("Der j-lawyer-Server hat mit Statuscode {} geantwortet{}", .0.as_u16(), status_hint(*.0))]
    Status(StatusCode),

    /// The response body could not be read or deserialized into the
    /// expected type.
    ///
    /// Message: `Antwort des j-lawyer-Servers konnte nicht verarbeitet werden`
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