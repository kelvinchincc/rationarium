/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use color_eyre::eyre::Result;
use sqlx::SqlitePool;

use crate::{
    dto::get_category_api::GetCategoryApiData, entity::category::Category, error::db_error::DbError,
};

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
pub async fn insert_category(db: &SqlitePool, category: &Category) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO categories (id, user_id, name, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(&category.id)
    .bind(&category.user_id)
    .bind(&category.name)
    .bind(category.created_at)
    .bind(category.updated_at)
    .execute(db)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(db_err) => {
            if db_err.is_unique_violation() {
                DbError::Conflict(db_err.to_string())
            } else {
                DbError::DriverError(db_err.to_string())
            }
        }
        _ => DbError::DriverError(e.to_string()),
    })?;

    Ok(())
}

/// Retrieves all categories for a specific user from the database.
///
/// # Arguments
/// * * `db` - A reference to the SqlitePool for database connection.
/// * * `user_id` - The ID of the user whose categories are to be retrieved.
/// # Returns
/// * * `Result<Vec<Category>, DbError>` - Returns a vector of Category entities if successful, otherwise returns a DbError.
/// # Errors
/// * * `DbError::DriverError` - If there is a database driver error during the retrieval process.
pub async fn get_categories(db: &SqlitePool, user_id: &str) -> Result<Vec<GetCategoryApiData>> {
    let categories = sqlx::query_as::<_, GetCategoryApiData>(
        r#"
        SELECT id, name
        FROM categories
        WHERE user_id = ?
        "#,
    )
    .bind(user_id)
    .fetch_all(db)
    .await
    .map_err(|e| DbError::DriverError(e.to_string()))?;

    Ok(categories)
}
