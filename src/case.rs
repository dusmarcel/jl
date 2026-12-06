use serde::{Serialize, Deserialize};
use jiff::ZonedDateTime;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    date_changed: ZonedDateTime,
    #[serde(rename = "externalID")]
    external_id: Option<String>,
    file_number: String,
    id: String,
    name: String,
    reason: String
}