/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use color_eyre::eyre::{Result, eyre};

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
