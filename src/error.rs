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
