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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_url_http() {
        let jlc = JLC::new("u", "p", "localhost", 8080, false);
        assert_eq!(jlc.base_url, "http://localhost:8080/j-lawyer-io/rest");
    }

    #[test]
    fn base_url_https() {
        let jlc = JLC::new("u", "p", "jl.example.com", 8443, true);
        assert_eq!(jlc.base_url, "https://jl.example.com:8443/j-lawyer-io/rest");
    }

    #[test]
    fn base_url_ipv4() {
        let jlc = JLC::new("u", "p", "192.168.1.10", 8080, false);
        assert_eq!(jlc.base_url, "http://192.168.1.10:8080/j-lawyer-io/rest");
    }

    #[test]
    fn base_url_ipv6_gets_brackets() {
        let jlc = JLC::new("u", "p", "::1", 8080, false);
        assert_eq!(jlc.base_url, "http://[::1]:8080/j-lawyer-io/rest");
    }

    #[test]
    fn base_url_ipv6_already_bracketed() {
        let jlc = JLC::new("u", "p", "[fd00::10]", 8443, true);
        assert_eq!(jlc.base_url, "https://[fd00::10]:8443/j-lawyer-io/rest");
    }

    #[test]
    fn credentials_are_stored() {
        let jlc = JLC::new("admin", "secret", "localhost", 8080, false);
        assert_eq!(jlc.user, "admin");
        assert_eq!(jlc.password, "secret");
    }

    /// `new` accepts literals, owned `String`s and `&String`.
    #[test]
    fn accepts_various_string_types() {
        let user = String::from("admin");
        let host = String::from("localhost");
        let jlc = JLC::new(&user, String::from("secret"), &host, 8080, false);
        assert_eq!(jlc.user, "admin");
        assert_eq!(jlc.password, "secret");
    }

    /// The client owns its data, so it can be returned from a function
    /// and moved into a spawned task.
    #[test]
    fn is_static_and_send() {
        fn assert_static_send<T: Send + Sync + 'static>(_: &T) {}
        let jlc = {
            let user = String::from("admin");
            JLC::new(&user, "secret", "localhost", 8080, false)
        };
        assert_static_send(&jlc);
    }
}