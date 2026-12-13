use reqwest::{Client, Response};
use serde::de::DeserializeOwned;

use crate::Error;

/// Client for the j-lawyer.org REST API.
///
/// A `JLC` holds the server's base URL, the credentials used for HTTP basic
/// authentication, and an HTTP connection pool. Create it once and reuse it
/// for all requests; every API method takes `&self`.
///
/// The API calls themselves are methods on this type, e.g.
/// [`JLC::cases_list`]. Endpoints not wrapped yet can be reached with
/// [`JLC::get`].
///
/// # Example
///
/// ```no_run
/// # async fn run() -> Result<(), jl::Error> {
/// let jlc = jl::JLC::new("admin", "secret", "jlawyer.example.com", 8080, false);
///
/// let cases = jlc.cases_list().await?;
/// println!("{} cases", cases.len());
/// # Ok(())
/// # }
/// ```
pub struct JLC {
    user: String,
    password: String,
    base_url: String,
    client: Client
}

impl JLC {
    /// Creates a client for the j-lawyer server at `host:port`.
    ///
    /// The REST API is expected below `/j-lawyer-io/rest`, the default path
    /// of j-lawyer.org installations. For `host = "jlawyer.example.com"`,
    /// `port = 8443` and `ssl = true` the base URL is
    /// `https://jlawyer.example.com:8443/j-lawyer-io/rest`.
    ///
    /// * `user`, `password` – credentials of a j-lawyer user, sent with every
    ///   request via HTTP basic authentication. Accepts `&str`, `String` or
    ///   `&String`.
    /// * `host` – host name, IPv4 or IPv6 address. IPv6 addresses may be
    ///   given with or without square brackets.
    /// * `port` – the server's HTTP(S) port.
    /// * `ssl` – `true` for HTTPS, `false` for plain HTTP. Note that with
    ///   plain HTTP the credentials travel unencrypted.
    ///
    /// No connection is made here. An unreachable server or wrong
    /// credentials only show up as an error on the first request.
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

    /// Sends an authenticated `GET` request and returns the raw response.
    ///
    /// `path` is appended to the base URL and must start with `/`,
    /// e.g. `"/v1/cases/list"`.
    ///
    /// This is a low-level escape hatch for endpoints this crate does not
    /// wrap yet. Unlike the typed API methods it does **not** check the
    /// response status; a `401` or `404` answer is returned as `Ok`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Http`] if the request could not be sent or no
    /// response was received.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn run(jlc: jl::JLC) -> Result<(), Box<dyn std::error::Error>> {
    /// let response = jlc.get("/v1/cases/list").await?;
    /// if response.status().is_success() {
    ///     println!("{}", response.text().await?);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(&self, path: &str) -> Result<Response, Error> {
        self.client.get(format!("{}{}", self.base_url, path))
            .basic_auth(&self.user, Some(&self.password))
            .send()
            .await
            .map_err(Error::Http)
    }

    /// Sends an authenticated `GET` request, checks the status and parses
    /// the JSON body as `T`.
    ///
    /// Shared implementation of the typed API methods such as
    /// [`JLC::cases_list`].
    ///
    /// # Errors
    ///
    /// * [`Error::Http`] – the server could not be reached.
    /// * [`Error::Status`] – the server answered with a non-success status.
    /// * [`Error::Json`] – the response body could not be parsed as `T`.
    pub(crate) async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T, Error> {
        let response = self.get(path).await?;

        if !response.status().is_success() {
            return Err(Error::Status(response.status()))
        }

        response.json().await.map_err(Error::Json)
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