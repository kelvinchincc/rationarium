// demo of using the template
use color_eyre::Result;
use poem_openapi::{OpenApi, payload::Json, types::ToJSON};
use tracing::info;

use crate::{
    api_errors, api_response,
    controller::ApiTag,
    dto::{get_todo_api::GetTodoResponses, post_todo_api::PostTodoRequest},
    error::service::{ServiceError, create_err},
};

pub struct TodoController;

#[OpenApi(tag = "ApiTag::TodoController")]
impl TodoController {
    #[oai(path = "/todo", method = "get")]
    pub async fn get_todo(&self) -> Result<GetTodoResponseType, GetTodoError> {
        // Simulate a service error
        Err(create_err(
            GetTodoError::NotFound,
            Some("Todo item not found".to_string()),
        ))
    }

    #[oai(path = "/todo", method = "post")]
    pub async fn new_todo(
        &self,
        body: Json<PostTodoRequest>,
    ) -> Result<PostTodoResponseType, PostTodoError> {
        info!("body: {}", body.to_json().unwrap());

        // Err(PostTodoError::from("Simulated".to_string())) // Return internal server error
        Ok(Default::default())
    }
}

api_errors!(pub GetTodoError { NotFound = 404 => "Todo item not found!" });
api_errors!(pub PostTodoError {});

api_response!(pub GetTodoResponseType, 200, GetTodoResponses, "200 Ok");
api_response!(pub PostTodoResponseType, 204, "Yes! It works!");
