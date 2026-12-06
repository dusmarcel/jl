use reqwest::{Client, Response};

pub struct JLC<'a> {
    user: &'a String,
    password: &'a String,
    host: &'a String,
    port: u32,
    ssl: bool,
    client: Client
}

impl<'a> JLC<'a> {
    pub fn new(user: &'a String, password: &'a String, host: &'a String, port: u32, ssl: bool) -> Self {
        JLC {
            user,
            password,
            host,
            port,
            ssl,
            client: Client::new()
        }
    }

    pub async fn execute(&self) -> Result<Response, reqwest::Error> {
        let url = if self.ssl {
            format!("https://{}:{}", self.host, self.port)
        } else {
            format!("http://{}:{}", self.host, self.port)
        };

        self.client.get(format!("{url}/j-lawyer-io/rest/v1/cases/list"))
            .basic_auth(&self.user, Some(&self.password))
            .send()
            .await
    }
}