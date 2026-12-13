use std::fmt;

use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    background: isize,
    cloud_host: Option<String>,
    cloud_path: Option<String>,
    cloud_port: isize,
    cloud_ssl: bool,
    display_name: String,
    event_type: String,
    href: Option<String>,
    id: String
}

impl std::fmt::Display for Calendar {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Hintergrundfarbe:    {}", self.background)?;
        if let Some(ref cloud_host) = self.cloud_host {
            writeln!(f, "Host für die Cloud:  {}", cloud_host)?;
        }
        if let Some(ref cloud_path) = self.cloud_path {
            writeln!(f, "Pfad auf dem Host:   {}", cloud_path)?;
        }
        writeln!(f, "Port auf dem Host:   {}", self.id)?;
        writeln!(f, "SSL-Verschlüsselung: {}", self.cloud_ssl)?;
        writeln!(f, "Anzeigename:         {}", self.display_name)?;
        writeln!(f, "Ereignistyp:         {}", self.event_type)?;
        if let Some(ref href) = self.href {
            writeln!(f, "Link:                {}", href)?;
        }
        write!(f, "ID:                  {}", self.id)
    }
}