//! API calls below `/v4/calendars`.

use crate::{Calendar, Error};

use crate::JLC;

impl JLC {
    /// Lists all calendars configured on the j-lawyer server.
    ///
    /// Calls `GET /v4/calendars/list`.
    ///
    /// # Errors
    ///
    /// * [`Error::Http`] – the server could not be reached.
    /// * [`Error::Status`] – the server answered with a non-success status,
    ///   e.g. `401 Unauthorized` for wrong credentials.
    /// * [`Error::Json`] – the response body is not a valid list of
    ///   calendars. This also happens if a single calendar in the list
    ///   cannot be parsed.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # async fn run(jlc: jl::JLC) -> Result<(), jl::Error> {
    /// for calendar in jlc.calendars_list().await? {
    ///     println!("{calendar}\n");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn calendars_list(&self) -> Result<Vec<Calendar>, Error> {
        self.get_json("/v4/calendars/list").await
    }
}