use reqwest::{Client, Response};

pub struct JLC<'a> {
    user: &'a String,
    password: &'a String,
    //host: &'a String,
    //port: u32,
    //ssl: bool,
    base_url: String,
    client: Client
}

impl<'a> JLC<'a> {
    pub fn new(user: &'a String, password: &'a String, host: &String, port: u32, ssl: bool) -> Self {
        let base_url = if ssl {
            format!("https://{}:{}/j-lawyer-io/rest", host, port)
        } else {
            format!("http://{}:{}/j-lawyer-io/rest", host, port)
        };
        
        JLC {
            user,
            password,
            //host,
            //port,
            //ssl,
            base_url,
            client: Client::new()
        }
    }

    pub async fn get(&self, path: &str) -> impl Future<Output = Result<Response, reqwest::Error>> {
        let url = format!("{}/{}", self.base_url, path);
        println!("{}", url);
        self.client.get(format!("{}/{}", self.base_url, path))
            .basic_auth(&self.user, Some(&self.password))
            .send()
    }        
}