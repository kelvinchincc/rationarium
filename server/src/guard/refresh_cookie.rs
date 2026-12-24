/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

use poem::Request;
use poem_openapi::{SecurityScheme, auth::ApiKey};

use crate::{
    service::{self, auth::JwtTokenType},
    types::{app_state::AppState, jwt_payload::JwtPayload},
};

#[derive(SecurityScheme)]
#[oai(
    ty = "api_key",
    key_name = "ref",
    key_in = "cookie",
    checker = "verify_auth"
)]
pub struct RefreshCookieAuth(pub JwtPayload);

async fn verify_auth(req: &Request, api_key: ApiKey) -> Option<JwtPayload> {
    let app_state = req.data::<AppState>()?;
    let token = api_key.key;

    log::debug!("Verifying JWT token: {}", token.as_str());
    service::auth::verify_auth(&app_state, &token.as_str(), JwtTokenType::Refresh)
        .await
        .ok()
}
