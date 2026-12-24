/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use color_eyre::eyre::Result;

use crate::{entity::user::User, repo::sqlite_repo, types::db_pool::DbPool};

/// Inserts a new user into the database.
/// # Arguments
/// * `db_pool` - A reference to the database connection pool.
/// * `user` - A reference to the `User` entity to be inserted.
/// # Returns
/// * `Result<()>` - Returns `Ok(())` if the insertion is successful, or an error if it fails.
/// # Errors
/// * Returns `DbError::Conflict` if a user with the same username already exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn insert_user(db_pool: &DbPool, user: &User) -> Result<()> {
    match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::users_repo::insert_user(&pool, &user),
    }
    .await?;

    Ok(())
}

/// Retrieves a user from the database by their ID.
/// # Arguments
/// * `db_pool` - A reference to the database connection pool.
/// * `user_id` - The ID of the user to retrieve.
/// # Returns
/// * `Result<User>` - Returns the `User` entity if found, or an error if not found or if a database error occurs.
/// # Errors
/// * Returns `DbError::NotFound` if no user with the specified ID exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn get_user_by_id(db_pool: &DbPool, user_id: &str) -> Result<User> {
    let user = match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::users_repo::get_user_by_id(&pool, user_id),
    }
    .await?;

    Ok(user)
}

/// Retrieves a user from the database by their username.
/// # Arguments
/// * `db_pool` - A reference to the database connection pool.
/// * `username` - The username of the user to retrieve.
/// # Returns
/// * `Result<User>` - Returns the `User` entity if found, or an error if not found or if a database error occurs.
/// # Errors
/// * Returns `DbError::NotFound` if no user with the specified username exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn get_user_by_username(db_pool: &DbPool, username: &str) -> Result<User> {
    let user = match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::users_repo::get_user_by_username(&pool, username),
    }
    .await?;

    Ok(user)
}

/// Updates an existing user in the database.
///
/// # Arguments
/// * `db_pool` - A reference to the database connection pool.
/// * `user` - A reference to the `User` entity with updated information.
/// # Returns
/// * `Result<()>` - Returns `Ok(())` if the update is successful, or an error if it fails.
/// # Errors
/// * Returns `DbError::NotFound` if no user with the specified ID exists.
/// * Returns `DbError::DriverError` for other database-related errors.
pub async fn update_user(db_pool: &DbPool, user: &User) -> Result<()> {
    match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::users_repo::update_user(&pool, &user),
    }
    .await?;

    Ok(())
}
