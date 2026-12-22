/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use crate::types::{config::Configs, db_pool::DbPool};

#[derive(Debug, Clone)]
#[allow(unused)]
pub struct AppState {
    pub configs: Configs,
    pub db_pool: DbPool,
}

impl AppState {
    pub fn new(db_pool: DbPool) -> Self {
        Self {
            db_pool,
            configs: Default::default(),
        }
    }
}
