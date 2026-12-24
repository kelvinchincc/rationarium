/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use crate::{entity::user::User, error::db_error::DbError};
use color_eyre::Result;

/// Inserts a new user into the database.
///
/// # Arguments
/// * * `db_pool` - A reference to the SQLite connection pool.
/// * `user` - A reference to the `User` entity to be inserted.
///
/// # Returns
/// * `Result<()>` - Returns `Ok(())` if the insertion is successful, or an error if it fails.
///
/// # Errors
/// * Returns `DbError::Conflict` if a user with the same username already exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn insert_user(db_pool: &sqlx::SqlitePool, user: &User) -> Result<()> {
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

/// Retrieves a user from the database by their ID.
///
/// # Arguments
/// * `db_pool` - A reference to the SQLite connection pool.
/// * `user_id` - The ID of the user to retrieve.
///
/// # Returns
/// * `Result<User>` - Returns the `User` entity if found, or an error if not found or if a database error occurs.
///
/// # Errors
/// * Returns `DbError::NotFound` if no user with the specified ID exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn get_user_by_id(db_pool: &sqlx::SqlitePool, user_id: &str) -> Result<User> {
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

/// Retrieves a user from the database by their username.
/// # Arguments
/// * `db_pool` - A reference to the SQLite connection pool.
/// * `username` - The username of the user to retrieve.
/// # Returns
/// * `Result<User>` - Returns the `User` entity if found, or an error if not found or if a database error occurs.
/// # Errors
/// * Returns `DbError::NotFound` if no user with the specified username exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn get_user_by_username(db_pool: &sqlx::SqlitePool, username: &str) -> Result<User> {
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

/// Updates an existing user in the database.
///
/// # Arguments
/// * `db_pool` - A reference to the SQLite connection pool.
/// * `user` - A reference to the `User` entity with updated information.
/// # Returns
/// * `Result<()>` - Returns `Ok(())` if the update is successful, or an error if it fails.
/// # Errors
/// * Returns `DbError::NotFound` if no user with the specified ID exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn update_user(db_pool: &sqlx::SqlitePool, user: &User) -> Result<()> {
    let result = sqlx::query(
        "UPDATE users SET username = ?, password_hash = ?, auth_seed = ?, refresh_seed = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&user.username)
    .bind(&user.password_hash)
    .bind(&user.auth_seed)
    .bind(&user.refresh_seed)
    .bind(user.updated_at)
    .bind(&user.id)
    .execute(db_pool)
    .await
    .map_err(|e| DbError::DriverError(e.to_string()))?;

    if result.rows_affected() <= 0 {
        return Err(DbError::NotFound(format!(
            "User with id {} does not exists.",
            user.id.as_str()
        ))
        .into());
    }

    Ok(())
}
