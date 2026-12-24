/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem_openapi::Object;
use serde::{Deserialize, Serialize};

use crate::entity::user::User;

#[derive(Debug, Clone, Serialize, Deserialize, Object)]
pub struct ProfileResponse {
    pub username: String,
}

impl From<User> for ProfileResponse {
    fn from(user: User) -> Self {
        Self {
            username: user.username,
        }
    }
}
