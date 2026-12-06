use crate::{Case, Error};

use crate::JLC;

impl JLC {
    pub async fn cases_list(&self) -> Result<Vec<Case>, Error> {
        let response = self.get("/v1/cases/list").await?;

        if !response.status().is_success() {
            return Err(Error::Status(response.status()))
        }

        response.json().await.map_err(Error::Json)
    }
}
