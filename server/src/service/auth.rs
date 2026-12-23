/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use color_eyre::eyre::{Result, eyre};
use jwt_simple::{algorithms::HS256Key, claims::Claims, prelude::*};
use rand::Rng;

use crate::types::{config::Configs, jwt_payload::JwtPayload};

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

pub fn verify_jwt_token(
    config: &Configs,
    token: &str,
    seed: &str,
    token_type: JwtTokenType,
) -> Result<JwtPayload> {
    let secret = config.jwt_secret;
    let key = HS256Key::from_bytes(&secret);

    let options = VerificationOptions::default();
    let cliams = key
        .verify_token::<JwtPayload>(token, Some(options))
        .map_err(|e| eyre!("Failed to verify JWT Token: {:?}", e.to_string()))?;
    let payload = cliams.custom;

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
