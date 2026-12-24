/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use color_eyre::Result;
use poem_openapi::Object;
use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, types::chrono};

use crate::service;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Object)]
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
    pub fn new(username: String, password: String) -> Result<Self> {
        let now = chrono::Utc::now().timestamp();

        Ok(Self {
            id: uuid::Uuid::new_v4().to_string(),
            username,
            password_hash: service::auth::hash_password(&password.as_str())?,
            auth_seed: service::auth::get_random_seed(),
            refresh_seed: service::auth::get_random_seed(),
            created_at: now,
            updated_at: now,
        })
    }

    #[allow(unused)]
    pub fn rotate_auth_seeds(&mut self) {
        self.auth_seed = service::auth::get_random_seed();
        self.refresh_seed = service::auth::get_random_seed();
        self.updated_at = chrono::Utc::now().timestamp();
    }

    #[allow(unused)]
    pub fn update_password(&mut self, new_password: String) -> Result<()> {
        self.password_hash = service::auth::hash_password(&new_password.as_str())?;
        self.updated_at = chrono::Utc::now().timestamp();
        Ok(())
    }

    #[allow(unused)]
    pub fn update_username(&mut self, new_username: String) {
        self.username = new_username;
        self.updated_at = chrono::Utc::now().timestamp();
    }
}
