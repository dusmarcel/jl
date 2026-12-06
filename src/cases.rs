//! API calls below `/v1/cases`.

use crate::{Case, Error};

use crate::JLC;

impl JLC {
    /// Lists all cases (*Akten*) visible to the authenticated user.
    ///
    /// Calls `GET /v1/cases/list`. Each [`Case`] contains overview data
    /// only.
    ///
    /// # Errors
    ///
    /// * [`Error::Http`] – the server could not be reached.
    /// * [`Error::Status`] – the server answered with a non-success status,
    ///   e.g. `401 Unauthorized` for wrong credentials.
    /// * [`Error::Json`] – the response body is not a valid list of cases.
    ///   This also happens if a single case in the list cannot be parsed.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn run(jlc: jl::JLC) -> Result<(), jl::Error> {
    /// for case in jlc.cases_list().await? {
    ///     println!("{case}\n");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn cases_list(&self) -> Result<Vec<Case>, Error> {
        let response = self.get("/v1/cases/list").await?;

        if !response.status().is_success() {
            return Err(Error::Status(response.status()))
        }

        response.json().await.map_err(Error::Json)
    }
}