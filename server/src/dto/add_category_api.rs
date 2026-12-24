/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use crate::entity::category::Category;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, poem_openapi::Object)]
pub struct AddCategoryApiPayload {
    pub name: String,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, poem_openapi::Object)]
pub struct AddCategoryApiData {
    pub id: String,
    pub name: String,
}

impl From<Category> for AddCategoryApiData {
    fn from(category: Category) -> Self {
        Self {
            id: category.id,
            name: category.name,
        }
    }
}
