/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use crate::{entity::user::User, error::db_error::DbError};
use color_eyre::Result;

pub async fn insert_user(db_pool: &sqlx::SqlitePool, user: &User) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, auth_seed, refresh_seed, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&user.id)
    .bind(&user.username)
    .bind(&user.password_hash)
    .bind(&user.auth_seed)
    .bind(&user.refresh_seed)
    .bind(user.created_at)
    .bind(user.updated_at)
    .execute(db_pool)
    .await.map_err(|e| match e.as_database_error() {
        Some(err) => {
            if err.is_unique_violation() {
                DbError::Conflict(err.to_string())
            } else {
                DbError::DriverError(err.to_string())
            }
        },
        _ => DbError::DriverError(e.to_string()),
    })?;

    Ok(())
}

pub async fn get_user_by_id(db_pool: &sqlx::SqlitePool, user_id: &str) -> Result<User, DbError> {
    let user = sqlx::query_as::<_, User>(r#"SELECT * FROM users WHERE id = ?"#)
        .bind(user_id)
        .fetch_one(db_pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                DbError::NotFound(format!("User with id '{}' not found", user_id))
            }
            _ => DbError::DriverError(e.to_string()),
        })?;

    Ok(user)
}

pub async fn get_user_by_username(
    db_pool: &sqlx::SqlitePool,
    username: &str,
) -> Result<User, DbError> {
    let user = sqlx::query_as::<_, User>(r#"SELECT * FROM users WHERE username = ?"#)
        .bind(username)
        .fetch_one(db_pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                DbError::NotFound(format!("User with username '{}' not found", username))
            }
            _ => DbError::DriverError(e.to_string()),
        })?;

    Ok(user)
}
