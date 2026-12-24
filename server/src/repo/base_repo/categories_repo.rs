/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use crate::{
    dto::get_category_api::GetCategoryApiData, entity::category::Category, repo::sqlite_repo,
    types::db_pool::DbPool,
};
use color_eyre::Result;

/// Inserts a new category into the database.
///
/// # Arguments
/// * * `db` - A reference to the SqlitePool for database connection.
/// * `category` - A reference to the Category entity to be inserted.
/// # Returns
/// * * `Result<(), DbError>` - Returns Ok(()) if successful, otherwise returns a DbError.
/// # Errors
/// * * `DbError::Conflict` - If a category with the same ID already exists.
/// * * `DbError::DriverError` - If there is a database driver error during the insertion process.
pub async fn insert_category(db: &DbPool, category: &Category) -> Result<()> {
    match db {
        DbPool::Sqlite(pool) => sqlite_repo::categories_repo::insert_category(&pool, &category),
    }
    .await?;

    Ok(())
}

/// Retrieves all categories for a specific user from the database.
/// # Arguments
/// * * `db` - A reference to the SqlitePool for database connection.
/// * * `user_id` - The ID of the user whose categories are to be retrieved.
/// # Returns
/// * * `Result<Vec<Category>, DbError>` - Returns a vector of Category entities if successful, otherwise returns a DbError.
/// # Errors
/// * * `DbError::DriverError` - If there is a database driver error during the retrieval process.
pub async fn get_categories(db: &DbPool, user_id: &str) -> Result<Vec<GetCategoryApiData>> {
    match db {
        DbPool::Sqlite(pool) => sqlite_repo::categories_repo::get_categories(&pool, user_id),
    }
    .await
}
