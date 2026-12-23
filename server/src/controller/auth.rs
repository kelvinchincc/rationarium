/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem::web::{
    Data,
    cookie::{Cookie, CookieJar, SameSite},
};
use poem_openapi::{
    OpenApi,
    payload::{Json, PlainText},
};

use crate::{
    api_errors, api_response,
    dto::login_api::{LoginApi, LoginResponse},
    error::{
        db_error::DbError,
        service::{BasicError, BasicUnauthorizedError, create_err},
    },
    guard::cookie::CookieAuth,
    repo::base_repo,
    service::{self, auth::JwtTokenType},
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
        cookies: &CookieJar,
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

        let mut result = service::auth::sign_jwt_token(&data.0, &user)
            .map_err(|e| create_err(LoginApiError::BadRequest, Some(e.to_string())))?;

        let mut auth_cookie = Cookie::new_with_str("auth", result.auth_token);
        auth_cookie.set_http_only(true);
        auth_cookie.set_path("/");
        auth_cookie.set_max_age(JwtTokenType::Access.get_duration().into());
        auth_cookie.set_secure(true);
        auth_cookie.set_same_site(SameSite::Lax);

        let mut refresh_cookie = Cookie::new_with_str("ref", result.refresh_token);
        refresh_cookie.set_http_only(true);
        refresh_cookie.set_path("/");
        refresh_cookie.set_max_age(JwtTokenType::Refresh.get_duration().into());
        refresh_cookie.set_secure(true);
        refresh_cookie.set_same_site(SameSite::Strict);

        result.auth_token = "cookie".into();
        result.refresh_token = "cookie".into();

        cookies.add(auth_cookie);
        cookies.add(refresh_cookie);
        Ok(result.into())
    }

    #[oai(path = "/logout", method = "post")]
    pub async fn logout(&self, cookies: &CookieJar) -> Result<NoContentResponse, BasicError> {
        for cookie_name in ["auth", "ref"] {
            if let Some(mut cookie) = cookies.get(cookie_name) {
                cookie.set_path("/");
                cookie.make_removal();
                cookies.add(cookie);
            }
        }

        Ok(Default::default())
    }

    #[oai(path = "/test-auth", method = "get")]
    pub async fn test_auth(
        &self,
        data: Data<&AppState>,
        auth: CookieAuth,
    ) -> Result<PlainText<String>, BasicUnauthorizedError> {
        let user = service::auth::me(data.0, &auth.0.uid).await?;

        Ok(PlainText(format!("Hi! {}!", user.username)))
    }
}

api_errors!(pub LoginApiError {
    BadRequest = 400 => "Invalid request body",
    Unauthorized = 401 => "Invalid username or password",
});

api_response!(pub LoginApiResponse, 200, LoginResponse, "Login successful");
