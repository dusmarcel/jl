use reqwest::{Client, Response};

use crate::Error;

pub struct JLC {
    user: String,
    password: String,
    base_url: String,
    client: Client
}

impl JLC {
    pub fn new(user: impl Into<String>, password: impl Into<String>, host: &str, port: u16, ssl: bool) -> Self {
        // IPv6 addresses must be enclosed in brackets inside a URL.
        let host = if host.contains(':') && !host.starts_with('[') {
            format!("[{host}]")
        } else {
            host.to_owned()
        };

        let base_url = if ssl {
            format!("https://{}:{}/j-lawyer-io/rest", host, port)
        } else {
            format!("http://{}:{}/j-lawyer-io/rest", host, port)
        };

        JLC {
            user: user.into(),
            password: password.into(),
            base_url,
            client: Client::new()
        }
    }

    pub async fn get(&self, path: &str) -> Result<Response, Error> {
        self.client.get(format!("{}{}", self.base_url, path))
            .basic_auth(&self.user, Some(&self.password))
            .send()
            .await
            .map_err(Error::Http)
    }
}
