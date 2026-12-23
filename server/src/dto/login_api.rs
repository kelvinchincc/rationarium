/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem_openapi::Object;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Object)]
pub struct LoginApi {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Object)]
pub struct LoginResponse {
    pub username: String,
    pub user_id: String,
    pub auth_token: String,
    pub refresh_token: String,
    pub auth_ttl: i64,
    pub refresh_ttl: i64,
}
