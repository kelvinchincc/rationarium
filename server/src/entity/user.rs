/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, types::chrono};

use crate::service;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub auth_seed: String,
    pub refresh_seed: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl User {
    pub fn new(username: String, password_hash: String) -> Self {
        let now = chrono::Utc::now().timestamp();

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            username,
            password_hash,
            auth_seed: service::auth::get_random_seed(),
            refresh_seed: service::auth::get_random_seed(),
            created_at: now,
            updated_at: now,
        }
    }
}
