/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use color_eyre::eyre::{Context, ContextCompat};

#[derive(Debug, Clone)]
pub struct Configs {
    pub jwt_secret: [u8; 32],
    pub initial_username: Option<String>,
    pub initial_password: Option<String>,
}

impl Default for Configs {
    fn default() -> Self {
        let jwt_secret = hex_string_to_bytes(
            &read_from_env("JWT_SECRET")
                .with_context(|| "Env variable JWT_SECRET is required")
                .unwrap()
                .as_str(),
        )
        .with_context(|| "Invalid JWT_SECRET format");

        Self {
            jwt_secret: jwt_secret.with_context(|| "Invalid JWT_SECRET").unwrap(),
            initial_password: read_from_env("INITIAL_PASSWORD"),
            initial_username: read_from_env("INITIAL_USERNAME"),
        }
    }
}

fn read_from_env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

fn hex_string_to_bytes(hex_str: &str) -> Option<[u8; 32]> {
    if hex_str.len() != 64 {
        return None;
    }

    let mut bytes = [0u8; 32];
    for i in 0..32 {
        let byte_str = &hex_str[i * 2..i * 2 + 2];
        match u8::from_str_radix(byte_str, 16) {
            Ok(byte) => bytes[i] = byte,
            Err(_) => return None,
        }
    }
    Some(bytes)
}
