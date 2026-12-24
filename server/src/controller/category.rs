/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem::web::Data;
use poem_openapi::{OpenApi, payload::Json};

use crate::{
    api_errors, api_response,
    dto::{
        add_category_api::{AddCategoryApiData, AddCategoryApiPayload},
        get_category_api::GetCategoryApiData,
    },
    entity::category::Category,
    error::service::BasicUnauthorizedError,
    guard::cookie::CookieAuth,
    repo::base_repo,
    types::app_state::AppState,
};

pub struct CategoryController;

#[OpenApi(
    prefix_path = "/category",
    tag = "crate::controller::ApiTag::CategoryController"
)]
impl CategoryController {
    #[oai(path = "/", method = "post")]
    pub async fn add_category(
        &self,
        data: Data<&AppState>,
        body: Json<AddCategoryApiPayload>,
        auth: CookieAuth,
    ) -> Result<AddCategoryApiResponse, AddCategoryApiError> {
        let new_cat = Category::new(auth.0.uid, body.name.clone());
        base_repo::categories_repo::insert_category(&data.0.db_pool, &new_cat).await?;

        Ok(AddCategoryApiData::from(new_cat).into())
    }

    #[oai(path = "/", method = "get")]
    pub async fn get_categories(
        &self,
        data: Data<&AppState>,
        auth: CookieAuth,
    ) -> Result<GetCategoriesApiResponse, BasicUnauthorizedError> {
        let categories =
            base_repo::categories_repo::get_categories(&data.db_pool, &auth.0.uid.as_str()).await?;
        Ok(categories.into())
    }
}

api_errors!(pub AddCategoryApiError {
    BadRequest = 400 => "Bad Request",
    Unauthorized = 401 => "Unauthorized",
});

api_response!(pub AddCategoryApiResponse, 200, AddCategoryApiData, "Category added successfully");
api_response!(pub GetCategoriesApiResponse, 200, Vec<GetCategoryApiData>, "Categories retrieved successfully");
