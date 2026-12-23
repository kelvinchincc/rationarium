/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use color_eyre::eyre::Result;

use crate::{
    entity::user::User, error::db_error::DbError, repo::sqlite_repo, types::db_pool::DbPool,
};

pub async fn insert_user(db_pool: &DbPool, user: &User) -> Result<(), DbError> {
    match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::users_repo::insert_user(&pool, &user),
    }
    .await?;

    Ok(())
}

pub async fn get_user_by_id(db_pool: &DbPool, user_id: &str) -> Result<User, DbError> {
    let user = match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::users_repo::get_user_by_id(&pool, user_id),
    }
    .await?;

    Ok(user)
}

pub async fn get_user_by_username(db_pool: &DbPool, username: &str) -> Result<User, DbError> {
    let user = match db_pool {
        DbPool::Sqlite(pool) => sqlite_repo::users_repo::get_user_by_username(&pool, username),
    }
    .await?;

    Ok(user)
}
