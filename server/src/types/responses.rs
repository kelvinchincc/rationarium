/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem_openapi::Object;
use poem_openapi::payload::Json;
use poem_openapi::types::{ParseFromJSON, ToJSON, Type};
use serde::{Deserialize, Serialize};

/// A generic response structure that can be used to wrap any type of data along with a message.
#[derive(Debug, Serialize, Deserialize, Object)]
#[allow(unused)]
pub struct BaseResponse<T: Type + ParseFromJSON + ToJSON> {
    pub data: T,
    pub success: bool,
}

impl<T: Type + ParseFromJSON + ToJSON> From<T> for BaseResponse<T> {
    fn from(data: T) -> Self {
        Self {
            data,
            success: true,
        }
    }
}

/// Generic response type structure
#[allow(unused)]
pub type BaseResponseType<T> = Json<BaseResponse<T>>;

/// Generic resposne structure for error responses.
#[derive(Debug, Serialize, Deserialize, Object)]
pub struct ErrorResponse {
    pub message: String,
    #[oai(default)]
    pub success: bool,
}

impl ErrorResponse {
    pub fn internal_default() -> Self {
        Self {
            message: "Internal Server Error".to_string(),
            success: false,
        }
    }
}

impl From<String> for ErrorResponse {
    fn from(message: String) -> Self {
        Self {
            message: message,
            success: false,
        }
    }
}

#[macro_export]
macro_rules! api_response {
    // With body
    ($(#[$meta:meta])* $vis:vis $name:ident, $status:tt, $data:ty $(, $desc:literal)?) => {
        #[derive(::poem_openapi::ApiResponse)]
        $(#[$meta])*
        $vis enum $name {
            $(#[doc = $desc])?
            #[oai(status = $status)]
            Success($crate::types::responses::BaseResponseType<$data>),
        }

        impl From<$data> for $name {
            /// Converts the given data into a successful API response.
            fn from(data: $data) -> Self {
                Self::Success(::poem_openapi::payload::Json(
                    $crate::types::responses::BaseResponse::from(data),
                ))
            }
        }
    };

    // No body
    ($(#[$meta:meta])* $vis:vis $name:ident, $status:tt $(, $desc:literal)?) => {
        #[derive(::poem_openapi::ApiResponse)]
        $(#[$meta])*
        $vis enum $name {
            $(#[doc = $desc])?
            #[oai(status = $status)]
            Success,
        }

        impl Default for $name {
            /// Returns a default successful API response.
            fn default() -> Self {
                Self::Success
            }
        }
    };
}

/// Shared `204 No Content` response. Its `Default` is the success value, so an endpoint
/// with no body can return `Ok(Default::default())` instead of declaring its own response enum.
api_response!(pub NoContentResponse, 204, "No Content");
