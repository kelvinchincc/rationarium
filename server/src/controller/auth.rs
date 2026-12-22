/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem_openapi::{OpenApi, payload::Json};

use crate::{
    dto::login_api::LoginApi, error::service::NotImplementedError,
    types::responses::NoContentResponse,
};

pub struct AuthController;

#[OpenApi(
    prefix_path = "/auth",
    tag = "crate::controller::ApiTag::AuthController"
)]
impl AuthController {
    #[oai(path = "/login", method = "post")]
    pub async fn login(
        &self,
        body: Json<LoginApi>,
    ) -> Result<NoContentResponse, NotImplementedError> {
        log::info!("Login with: {:?}", body);

        Ok(Default::default())
    }

    #[oai(path = "/logout", method = "post")]
    pub async fn logout(&self) -> Result<NoContentResponse, NotImplementedError> {
        Err(NotImplementedError::default())
    }
}
