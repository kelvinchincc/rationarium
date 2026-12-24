/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use color_eyre::eyre::{Result, eyre};
use jwt_simple::{algorithms::HS256Key, claims::Claims, prelude::*};
use rand::Rng;

use crate::{
    dto::login_api::LoginResponse,
    entity::user::User,
    error::service::ServiceError,
    repo::base_repo::users_repo,
    types::{app_state::AppState, config::Configs, db_pool::DbPool, jwt_payload::JwtPayload},
};

pub fn hash_password(password: &str) -> Result<String> {
    let b_password = password.as_bytes();
    let argon2 = Argon2::default();
    let result = argon2
        .hash_password(b_password)
        .map_err(|e| eyre!("Error hash password: {:?}", e))?;

    Ok(result.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let b_password = password.as_bytes();
    let parsed_hash = PasswordHash::new(hash);

    if parsed_hash.is_err() {
        log::error!("Error parsing password hash: {:?}", parsed_hash.err());
        return false;
    }

    let parsed_hash = parsed_hash.unwrap();
    let argon2 = Argon2::default();
    let result = argon2.verify_password(&b_password, &parsed_hash);

    result.is_ok()
}

pub fn generate_jwt_token(
    config: &Configs,
    user_id: &str,
    seed: &str,
    token_type: JwtTokenType,
) -> Result<String> {
    let secret = config.jwt_secret;
    let key = HS256Key::from_bytes(&secret);
    let payload = JwtPayload {
        uid: user_id.to_string(),
        sed: seed.to_string(),
        typ: token_type.as_str().to_string(),
    };

    let claim = Claims::with_custom_claims(payload, token_type.get_duration());
    let signed = key
        .authenticate(claim)
        .map_err(|e| eyre!("Failed to sign JWT Token: {:?}", e.to_string()))?;
    Ok(signed)
}

pub async fn verify_jwt_token(
    config: &Configs,
    db_pool: &DbPool,
    token: &str,
    token_type: JwtTokenType,
) -> Result<JwtPayload> {
    let secret = config.jwt_secret;
    let key = HS256Key::from_bytes(&secret);

    let options = VerificationOptions::default();
    let cliams = key
        .verify_token::<JwtPayload>(token, Some(options))
        .map_err(|e| eyre!("Failed to verify JWT Token: {:?}", e.to_string()))?;
    let payload = cliams.custom;
    let user = users_repo::get_user_by_id(db_pool, &payload.uid).await?;
    let seed = match token_type {
        JwtTokenType::Access => user.auth_seed,
        JwtTokenType::Refresh => user.refresh_seed,
    };

    if payload.typ != token_type.as_str() {
        return Err(eyre!(
            "Invalid token type: expected {}, got {}",
            token_type.as_str(),
            payload.typ
        ));
    }

    if payload.uid.is_empty() || payload.sed.is_empty() {
        return Err(eyre!("Invalid token payload: {:?}", payload));
    }

    if payload.sed != seed {
        return Err(eyre!("Invalid token seed: {:?}", payload.sed));
    }

    Ok(payload)
}

#[allow(unused)]
pub enum JwtTokenType {
    Access,
    Refresh,
}

impl JwtTokenType {
    pub fn as_str(&self) -> &str {
        match self {
            JwtTokenType::Access => "acs",
            JwtTokenType::Refresh => "rfs",
        }
    }

    pub fn get_duration(&self) -> Duration {
        match self {
            JwtTokenType::Access => Duration::from_mins(15),
            JwtTokenType::Refresh => Duration::from_days(14),
        }
    }
}

pub fn get_random_seed() -> String {
    let mut rng = rand::rng();
    let mut seed: [u8; 32] = [0; 32];

    rng.fill_bytes(&mut seed);
    hex::encode(seed)
}

pub fn sign_jwt_token(app_state: &AppState, user: &User) -> Result<LoginResponse> {
    let auth_token = generate_jwt_token(
        &app_state.configs,
        &user.id,
        &user.auth_seed,
        JwtTokenType::Access,
    )?;
    let refresh_token = generate_jwt_token(
        &app_state.configs,
        &user.id,
        &user.refresh_seed,
        JwtTokenType::Refresh,
    )?;

    let auth_ttl = JwtTokenType::Access.get_duration().as_secs() as i64;
    let refresh_ttl = JwtTokenType::Refresh.get_duration().as_secs() as i64;

    Ok(LoginResponse {
        username: user.username.clone(),
        user_id: user.id.clone(),
        auth_token,
        refresh_token,
        auth_ttl,
        refresh_ttl,
    })
}

/// Verify the JWT token and return the payload if valid.
///
/// This function checks the token type (access or refresh) and verifies the token against the secret key and the user's
/// seed stored in the database. If the token is invalid or expired, it returns an error.
///
/// # Arguments
/// * `app_state` - The application state containing the database pool and configs
/// * `jwt_token` - The JWT token to verify
/// * `token_type` - The type of JWT token to verify (access or refresh)
///
/// # Returns
/// * `Result<JwtPayload, ServiceError>` - The JWT payload if valid, or an error if invalid
///
/// # Errors
/// * `ServiceError::Unauthorized` - If the token is invalid or expired
///
/// # Examples
/// ```rs
/// let jwt_payload = verify_auth(&app_state, &cookies, JwtTokenType::Access).await?;
/// ```
pub async fn verify_auth(
    app_state: &AppState,
    jwt_token: &str,
    token_type: JwtTokenType,
) -> Result<JwtPayload, ServiceError> {
    let jwt_payload = verify_jwt_token(
        &app_state.configs,
        &app_state.db_pool,
        &jwt_token,
        token_type,
    )
    .await
    .map_err(|e| {
        log::debug!("Error verifying JWT token: {:?}", e);
        ServiceError::Unauthorized("Invalid token".into())
    })?;

    Ok(jwt_payload)
}

#[allow(unused)]
/// Get the user from the database by user ID.
///
/// This function retrieves the user from the database using the provided user ID. If the user is not found, it returns
/// an error.
/// # Arguments
/// * `app_state` - The application state containing the database pool and configs
/// * `user_id` - The ID of the user to retrieve
/// # Returns
/// * `Result<User, ServiceError>` - The user if found, or an error if not found
/// # Errors
/// * `ServiceError::Unauthorized` - If the user is not found in the database
pub async fn me(app_state: &AppState, user_id: &str) -> Result<User> {
    let user = users_repo::get_user_by_id(&app_state.db_pool, user_id)
        .await
        .map_err(|e| {
            log::debug!("Error getting user by id: {:?}", e);
            ServiceError::Unauthorized("Invalid token".into())
        })?;

    Ok(user)
}
