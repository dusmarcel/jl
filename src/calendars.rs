use crate::{Case, Error};

use crate::JLC;

impl JLC {
    pub async fn calendars_list(&self) -> Result<Vec<Case>, Error> {
        let response = self.get("/v4/calendars/list").await?;

        if !response.status().is_success() {
            return Err(Error::Status(response.status()))
        }

        response.json().await.map_err(Error::Json)
    }
}