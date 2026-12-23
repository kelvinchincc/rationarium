/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem::web::Data;
use poem_openapi::{OpenApi, payload::Json};

use crate::{
    api_errors, api_response,
    dto::login_api::{LoginApi, LoginResponse},
    error::{
        db_error::DbError,
        service::{NotImplementedError, create_err},
    },
    repo::base_repo,
    service,
    types::{app_state::AppState, responses::NoContentResponse},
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
        data: Data<&AppState>,
        body: Json<LoginApi>,
    ) -> Result<LoginApiResponse, LoginApiError> {
        let user =
            base_repo::users_repo::get_user_by_username(&data.db_pool, &body.username.as_str())
                .await
                .map_err(|e| match e {
                    DbError::NotFound(_) => create_err(LoginApiError::Unauthorized, None),
                    _ => {
                        log::error!("Error getting user by username: {:?}", e);
                        Default::default()
                    }
                })?;

        if !service::auth::verify_password(&body.password, &user.password_hash) {
            return Err(create_err(LoginApiError::Unauthorized, None));
        }

        let result = service::auth::sign_jwt_token(&data.0, &user)
            .map_err(|e| create_err(LoginApiError::BadRequest, Some(e.to_string())))?;

        Ok(result.into())
    }

    #[oai(path = "/logout", method = "post")]
    pub async fn logout(&self) -> Result<NoContentResponse, NotImplementedError> {
        Err(NotImplementedError::default())
    }
}

api_errors!(pub LoginApiError {
    BadRequest = 400 => "Invalid request body",
    Unauthorized = 401 => "Invalid username or password",
});

api_response!(pub LoginApiResponse, 200, LoginResponse, "Login successful");
