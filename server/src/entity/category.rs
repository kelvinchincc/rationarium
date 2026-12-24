/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem_openapi::Object;
use serde::{Deserialize, Serialize};
use sqlx::{prelude::FromRow, types::chrono};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Object)]
pub struct Category {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Category {
    #[allow(unused)]
    pub fn new(user_id: String, name: String) -> Self {
        let now = chrono::Utc::now().timestamp();

        Self {
            id: uuid::Uuid::now_v7().to_string(),
            user_id,
            name,
            created_at: now,
            updated_at: now,
        }
    }

    #[allow(unused)]
    pub fn update_name(&mut self, name: String) {
        self.name = name;
        self.updated_at = chrono::Utc::now().timestamp();
    }
}
