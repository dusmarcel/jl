use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    background: isize,
    cloud_host: String,
    cloud_path: String,
    cloud_port: isize,
    cloud_ssl: bool,
    display_name: String,
    event_type: String,
    href: String,
    id: String
}

impl std::fmt::Display for Calendar {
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