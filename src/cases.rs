use crate::{Case, Error};

use crate::JLC;

impl JLC<'_> {
    pub async fn cases_list(self) -> Result<Vec<Case>, Error> {
        let response = self.get("/v1/cases/list").await.await.map_err(Error::Http)?;

        if !response.status().is_success() {
            return Err(Error::Status(response.status()))
        }

        response.json().await.map_err(Error::Json)
    }
}