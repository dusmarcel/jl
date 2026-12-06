use std::fmt;

use serde::{Serialize, Deserialize};
use jiff::ZonedDateTime;

#[derive(Debug, Serialize, Deserialize)]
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

impl std::fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Kurzrubrum:   {}", self.name)?;
        writeln!(f, "wegen:        {}", self.reason)?;
        writeln!(f, "Aktenzeichen: {}", self.file_number)?;
        writeln!(f, "ID:           {}", self.id)?;
        if let Some(ref external_id) =  self.external_id {
            writeln!(f, "Externe ID:   {}", external_id)?;    
        }
        write!(f, "Geändert am:  {}", self.date_changed)
    }
}