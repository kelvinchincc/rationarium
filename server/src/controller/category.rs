/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem_openapi::{OpenApi, payload::Json};

use crate::{
    api_errors, api_response,
    dto::add_category_api::{AddCategoryApiData, AddCategoryApiPayload},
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
        body: Json<AddCategoryApiPayload>,
    ) -> Result<AddCategoryApiResponse, AddCategoryApiError> {
        Ok(AddCategoryApiData {
            id: uuid::Uuid::now_v7().to_string(),
            name: body.0.name,
        }
        .into())
    }
}

api_errors!(pub AddCategoryApiError {
    BadRequest = 400 => "Bad Request",
    Unauthorized = 401 => "Unauthorized",
});

api_response!(pub AddCategoryApiResponse, 200, AddCategoryApiData, "Category added successfully");
