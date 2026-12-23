/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("Confilcting data in the database: {0}")]
    Conflict(String),
    #[error("Data not found in the database: {0}")]
    NotFound(String),
    #[error("Unexpected database error: {0}")]
    DriverError(String),
}
