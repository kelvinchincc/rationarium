/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use std::str::FromStr;

use color_eyre::{Result, eyre::ContextCompat};
use poem::{
    EndpointExt, IntoEndpoint, IntoResponse,
    middleware::{CookieJarManager, Cors},
    web::Json,
};
use poem_openapi::{OpenApiService, error::AuthorizationError};
use sqlx::Row;

use crate::{
    repo::base_repo,
    types::{app_state::AppState, db_pool::DbPool},
};

mod controller;
mod dto;
mod entity;
mod error;
mod guard;
mod repo;
mod service;
mod types;

const API_VERSION: &str = "1.0.0";
const API_TITLE: &str = "Rationarium API";
const API_IP: &str = "0.0.0.0:3000";

#[tokio::main]
async fn main() -> Result<()> {
    init_env()?;
    let app_state = create_app_state().await?;
    first_time_setup(&app_state).await?;

    let controllers = {
        use controller::{auth, category};
        (auth::AuthController, category::CategoryController)
    };
    let api_service = OpenApiService::new(controllers, API_TITLE, API_VERSION).server("/api");
    let ui = api_service.swagger_ui();
    let api_service = api_service
        .into_endpoint()
        .catch_error(|_: AuthorizationError| async move {
            (
                poem::http::StatusCode::UNAUTHORIZED,
                Json(types::responses::ErrorResponse {
                    success: false,
                    message: "Unauthorized".to_string(),
                }),
            )
                .into_response()
        });

    let app = poem::Route::new()
        .nest("/docs", ui)
        .nest("/api", api_service)
        .with(Cors::new())
        .with(CookieJarManager::new())
        .data(app_state);
    poem::Server::new(poem::listener::TcpListener::bind(API_IP))
        .run(app)
        .await?;

    Ok(())
}

fn init_env() -> Result<()> {
    color_eyre::install()?;
    dotenvy::dotenv()?;

    if std::env::var_os("RUST_LOG").is_none() {
        unsafe { std::env::set_var("RUST_LOG", "rationarium=info,poem::server=info") };
    }

    if std::env::var("RUST_SPANTRACE").is_err() {
        unsafe { std::env::set_var("RUST_SPANTRACE", "0") };
    }

    tracing_subscriber::fmt::init();

    Ok(())
}

async fn create_app_state() -> Result<AppState> {
    let db_options = sqlx::sqlite::SqliteConnectOptions::from_str("./data/rationarium.db")?
        .create_if_missing(true);
    let db_pool = sqlx::SqlitePool::connect_with(db_options).await?;
    migrate_sqlite(&db_pool).await?;
    Ok(AppState::new(DbPool::Sqlite(db_pool)))
}

async fn migrate_sqlite(pool: &sqlx::sqlite::SqlitePool) -> Result<()> {
    log::info!("Migrating sqlite database...");
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

async fn first_time_setup(app_state: &AppState) -> Result<()> {
    log::info!("Preparing to setup the app...");

    let need_setup = match &app_state.db_pool {
        DbPool::Sqlite(pool) => {
            let row = sqlx::query("SELECT COUNT(*) as count FROM users")
                .fetch_one(pool)
                .await?;
            let count: i64 = row.try_get("count")?;
            count == 0
        }
    };

    if !need_setup {
        log::info!("App is already setup. Skipping first time setup.");
        return Ok(());
    }

    log::info!("App is not setup. Proceeding with first time setup...");
    let initial_username = app_state
        .configs
        .initial_username
        .clone()
        .with_context(|| "INITIAL_USERNAME is required for first time setup")?;
    let initial_password = app_state
        .configs
        .initial_password
        .clone()
        .with_context(|| "INITIAL_PASSWORD is required for first time setup")?;

    let initial_user = entity::user::User::new(initial_username, initial_password)?;
    base_repo::users_repo::insert_user(&app_state.db_pool, &initial_user).await?;

    Ok(())
}
