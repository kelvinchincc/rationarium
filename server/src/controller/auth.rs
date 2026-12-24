/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem::web::{
    Data,
    cookie::{Cookie, CookieJar, SameSite},
};
use poem_openapi::{OpenApi, payload::Json};

use crate::{
    api_errors, api_response,
    dto::{
        login_api::{LoginApi, LoginResponse},
        profile_api::ProfileResponse,
        update_profile_api::{UpdateProfilePasswordRequest, UpdateProfileUsernameRequest},
    },
    error::{
        db_error::DbError,
        service::{BasicUnauthorizedError, DefaultServiceError, create_err},
    },
    guard::{cookie::CookieAuth, refresh_cookie::RefreshCookieAuth},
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
                .map_err(|e| match e.downcast_ref() {
                    Some(DbError::NotFound(_)) => create_err(LoginApiError::Unauthorized, None),
                    _ => e.into(),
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
    pub async fn logout(
        &self,
        cookies: &CookieJar,
    ) -> Result<NoContentResponse, DefaultServiceError> {
        for cookie_name in ["auth", "ref"] {
            if let Some(mut cookie) = cookies.get(cookie_name) {
                cookie.set_path("/");
                cookie.make_removal();
                cookies.add(cookie);
            }
        }

        Ok(Default::default())
    }

    #[oai(path = "/me", method = "get")]
    pub async fn me(
        &self,
        data: Data<&AppState>,
        auth: CookieAuth,
    ) -> Result<GetUserProfileResponse, BasicUnauthorizedError> {
        let me = service::auth::me(&data.0, &auth.0.uid)
            .await
            .map_err(|_| create_err(BasicUnauthorizedError::Unauthorized, None))?;

        Ok(ProfileResponse::from(me).into())
    }

    #[oai(path = "/refresh", method = "post")]
    pub async fn refresh_auth(
        &self,
        data: Data<&AppState>,
        cookies: &CookieJar,
        auth: RefreshCookieAuth,
    ) -> Result<LoginApiResponse, BasicUnauthorizedError> {
        let user = service::auth::me(&data.0, &auth.0.uid).await?;
        let mut new_token = service::auth::sign_jwt_token(&data.0, &user)
            .map_err(|_| create_err(BasicUnauthorizedError::Unauthorized, None))?;

        let mut auth_cookie = Cookie::new_with_str("auth", new_token.auth_token);
        auth_cookie.set_http_only(true);
        auth_cookie.set_path("/");
        auth_cookie.set_max_age(JwtTokenType::Access.get_duration().into());
        auth_cookie.set_secure(true);
        auth_cookie.set_same_site(SameSite::Lax);

        let mut refresh_cookie = Cookie::new_with_str("ref", new_token.refresh_token);
        refresh_cookie.set_http_only(true);
        refresh_cookie.set_path("/");
        refresh_cookie.set_max_age(JwtTokenType::Refresh.get_duration().into());
        refresh_cookie.set_secure(true);
        refresh_cookie.set_same_site(SameSite::Strict);

        cookies.add(auth_cookie);
        cookies.add(refresh_cookie);

        new_token.auth_token = "cookie".into();
        new_token.refresh_token = "cookie".into();
        Ok(new_token.into())
    }

    #[oai(path = "/logout-all", method = "post")]
    pub async fn logout_all(
        &self,
        data: Data<&AppState>,
        auth: CookieAuth,
    ) -> Result<NoContentResponse, BasicUnauthorizedError> {
        let mut me = service::auth::me(&data.0, &auth.0.uid).await?;
        me.rotate_auth_seeds();
        base_repo::users_repo::update_user(&data.db_pool, &me)
            .await
            .map_err(|e| match e.downcast_ref() {
                Some(DbError::NotFound(_)) => {
                    create_err(BasicUnauthorizedError::Unauthorized, None)
                }
                _ => e.into(),
            })?;

        Ok(Default::default())
    }

    #[oai(path = "/update-password", method = "post")]
    pub async fn update_password(
        &self,
        data: Data<&AppState>,
        body: Json<UpdateProfilePasswordRequest>,
        auth: CookieAuth,
    ) -> Result<NoContentResponse, ProfileUpdateError> {
        if body.password != body.repeat_password {
            return Err(create_err(
                ProfileUpdateError::BadRequest,
                Some("Passwords do not match".into()),
            ));
        }

        if body.password.len() < 8 {
            return Err(create_err(
                ProfileUpdateError::BadRequest,
                Some("Password must be at least 8 characters long".into()),
            ));
        }

        let mut me = service::auth::me(&data.0, &auth.0.uid)
            .await
            .map_err(|e| create_err(ProfileUpdateError::BadRequest, Some(e.to_string())))?;
        me.update_password(body.password.clone())
            .map_err(|e| create_err(ProfileUpdateError::BadRequest, Some(e.to_string())))?;
        base_repo::users_repo::update_user(&data.db_pool, &me)
            .await
            .map_err(|e| create_err(ProfileUpdateError::BadRequest, Some(e.to_string())))?;

        Ok(Default::default())
    }

    #[oai(path = "/update-username", method = "post")]
    pub async fn update_username(
        &self,
        data: Data<&AppState>,
        body: Json<UpdateProfileUsernameRequest>,
        auth: CookieAuth,
    ) -> Result<NoContentResponse, ProfileUpdateError> {
        let mut me = service::auth::me(&data.0, &auth.0.uid)
            .await
            .map_err(|e| create_err(ProfileUpdateError::Unauthorized, Some(e.to_string())))?;
        me.update_username(body.username.clone());
        base_repo::users_repo::update_user(&data.db_pool, &me)
            .await
            .map_err(|e| match e.downcast_ref() {
                Some(DbError::NotFound(_)) => create_err(
                    ProfileUpdateError::BadRequest,
                    Some("User not found".into()),
                ),
                _ => create_err(ProfileUpdateError::BadRequest, Some(e.to_string())),
            })?;

        Ok(Default::default())
    }
}

api_errors!(pub LoginApiError {
    BadRequest = 400 => "Invalid request body",
    Unauthorized = 401 => "Invalid username or password",
});
api_errors!(pub ProfileUpdateError {
    Unauthorized = 401 => "Unauthorized",
    BadRequest = 400 => "Invalid request body",
});

api_response!(pub LoginApiResponse, 200, LoginResponse, "Login successful");
api_response!(pub GetUserProfileResponse, 200, ProfileResponse, "User profile retrieved successfully");
