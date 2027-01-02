/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2025 Kovács Dávid <kapcsolat@kovacsdavid.dev>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published
 * by the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use crate::common::AppStateInterface;
use crate::common::dto::{EmptyType, SimpleMessageResponse, SuccessResponseBuilder, UuidParam};
use crate::common::error::v2::AppErrorVisibility;
use crate::common::extractors::AuthenticatedService;
use crate::common::extractors::{ClientContext, UserInput};
use crate::common::handler::{HandlerResult, MapToAppError};
use crate::common::query_parser::ResourceQuery;
use crate::tenant::inventory_movements::dto::user_input::{
    InventoryMovementUserInput, InventoryMovementUserInputHelper,
};
use crate::tenant::inventory_movements::service::InventoryMovementService;
use crate::tenant::inventory_movements::types::{
    InventoryMovementFilterBy, InventoryMovementOrderBy,
};
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use serde_json::json;
use std::collections::HashMap;
use std::str::FromStr;
#[cfg(test)]
use std::sync::Arc;
use tracing::{Level, instrument};
use uuid::Uuid;

#[utoipa::path(
    get, path = "/api/inventory_movements/get", tag = "Inventory Movements",
    summary = "Get an inventory movement",
    params(("uuid" = uuid::Uuid, Query, description = "Movement ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Inventory movement", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::inventory_movements::model::InventoryMovement>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Movement not found")
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::get",
    skip(service)
)]
pub async fn get<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    let result = (service.get(payload.uuid).await)
        .map_to_app_error(service.app_state())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/inventory_movements/get_full", tag = "Inventory Movements",
    summary = "Get an inventory movement with full details",
    params(("uuid" = uuid::Uuid, Query, description = "Movement ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Full inventory movement", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::inventory_movements::model::InventoryMovement>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Movement not found")
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::get_full",
    skip(service)
)]
pub async fn get_full<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    let result = (service.get_full(payload.uuid).await)
        .map_to_app_error(service.app_state())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    post, path = "/api/inventory_movements/create", tag = "Inventory Movements",
    summary = "Create an inventory movement",
    request_body = InventoryMovementUserInputHelper,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Movement created", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::inventory_movements::model::InventoryMovement>),
        (status = 401, description = "Authentication required"),
        (status = 422, description = "Invalid input")
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::create",
    skip(service)
)]
pub async fn create<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    UserInput(user_input, _): UserInput<
        InventoryMovementUserInput,
        InventoryMovementUserInputHelper,
    >,
) -> HandlerResult {
    let result = (service.insert(&user_input).await)
        .map_to_app_error(service.app_state())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::CREATED)
        .data(result)
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    put, path = "/api/inventory_movements/update", tag = "Inventory Movements",
    summary = "Update an inventory movement",
    request_body = InventoryMovementUserInputHelper,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Movement updated", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::inventory_movements::model::InventoryMovement>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Movement not found"),
        (status = 422, description = "Invalid input")
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::update",
    skip(service)
)]
pub async fn update<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    UserInput(user_input, _): UserInput<
        InventoryMovementUserInput,
        InventoryMovementUserInputHelper,
    >,
) -> HandlerResult {
    let result = (service.update(&user_input).await)
        .map_to_app_error(service.app_state())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    delete, path = "/api/inventory_movements/delete", tag = "Inventory Movements",
    summary = "Delete an inventory movement",
    params(("uuid" = uuid::Uuid, Query, description = "Movement ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Movement deleted", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::common::dto::SimpleMessageResponse>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Movement not found")
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::delete",
    skip(service)
)]
pub async fn delete<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    (service.delete(payload.uuid).await)
        .map_to_app_error(service.app_state())
        .await?;

    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(SimpleMessageResponse::new(
            "A készletmozgás törlése sikeresen megtörtént",
        ))
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/inventory_movements/list", tag = "Inventory Movements",
    summary = "List inventory movements",
    params(
        (
            "q" = Option<String>, Query, description = "Optional filtering, ordering, and paging expression"
        ),
        (
            "inventory_id" = uuid::Uuid, Query, description = "Inventory ID whose movements to list (can not be present with workheet_id)"
        ),
        (
            "worksheet_id" = uuid::Uuid, Query, description = "Worksheet related inventory movements (can not be present with inventory_id)"
        )
    ),
    security(("bearer_auth" = [])),
    responses(
        (
            status = 200,
            description = "Page of inventory movements",
            body = crate::common::dto::SuccessResponse<crate::common::dto::PaginatorMeta, Vec<crate::tenant::inventory_movements::model::InventoryMovementFull>>
        ),
        (
            status = 401,
            description = "Authentication required"
        )
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::list",
    skip(service)
)]
pub async fn list<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    Query(payload): Query<HashMap<String, String>>,
) -> HandlerResult {
    let q = payload.get("q").map_or("", String::as_str);
    let inventory_id = match payload.get("inventory_id") {
        Some(inventory_id) => Some(
            inventory_id
                .parse::<Uuid>()
                .map_to_app_error(service.app_state())
                .await?,
        ),
        None => None,
    };
    let worksheet_id = match payload.get("worksheet_id") {
        Some(worksheet_id) => Some(
            worksheet_id
                .parse::<Uuid>()
                .map_to_app_error(service.app_state())
                .await?,
        ),
        None => None,
    };

    let resource_query =
        (ResourceQuery::<InventoryMovementOrderBy, InventoryMovementFilterBy>::from_str(q))
            .map_to_app_error(service.app_state())
            .await?;

    let (meta, data) = match (inventory_id, worksheet_id) {
        (None, None) => {
            return Err((
                Level::DEBUG,
                StatusCode::BAD_REQUEST,
                AppErrorVisibility::UserFacing,
                json!({"message": "Add meg a raktárkészlet vagy a munkalap azonosítót"}),
            )
                .into());
        }
        (None, Some(worksheet_id)) => {
            service
                .get_paged_by_worksheet_id(&resource_query, worksheet_id)
                .await?
        }
        (Some(inventory_id), None) => {
            service
                .get_paged_by_inventory_id(&resource_query, inventory_id)
                .await?
        }
        (Some(_), Some(_)) => return Err((
            Level::DEBUG,
            StatusCode::BAD_REQUEST,
            AppErrorVisibility::UserFacing,
            json!({
                "message":
                    "Egyszerre csak a raktárkészlet vagy a munkalap azonosító megadása lehetséges!"
            }),
        )
            .into()),
    };

    Ok((SuccessResponseBuilder::new()
        .status_code(StatusCode::OK)
        .meta(meta)
        .data(data)
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/inventory_movements/select_list", tag = "Inventory Movements",
    summary = "Get inventory movement select-list items",
    params(("list" = Option<String>, Query, description = "Select-list type")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Select-list items", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, Vec<crate::common::model::SelectOption>>),
        (status = 401, description = "Authentication required")
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::select_list",
    skip(service)
)]
pub async fn select_list<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    Query(payload): Query<HashMap<String, String>>,
) -> HandlerResult {
    let list_type = payload
        .get("list")
        .cloned()
        .unwrap_or(String::from("missing_list"));
    let result = (service.get_select_list_items(&list_type).await)
        .map_to_app_error(service.app_state())
        .await?;

    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/inventory_movements/print", tag = "Inventory Movements",
    summary = "Print an inventory movement as PDF",
    params(("uuid" = uuid::Uuid, Query, description = "Movement ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "PDF document", body = crate::common::api_docs::PdfDocument, content_type = "application/pdf", headers(("Content-Disposition" = String))),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Movement not found")
    )
)]
#[instrument(
    name = "obvia::tenant::inventory_movements::handler::print",
    skip(service)
)]
pub async fn print<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    let pdf = (service.print(payload.uuid).await)
        .map_to_app_error(service.app_state())
        .await?;
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/pdf".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!(r#"inline; filename="{}""#, payload.uuid)
            .parse()
            .unwrap(),
    );
    Ok((StatusCode::OK, headers, pdf).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::TEST_TZ;
    use crate::common::dto::PaginatorMeta;
    use crate::common::error::RepositoryError;
    use crate::common::handler::tests::{
        extract_json_response, generate_expired_jwt, generate_jwt_with_invalid_signature,
        generate_valid_jwt,
    };
    use crate::common::pdf::tests::{PDF_GENERATOR_TEST_SYNC, extract_pdf_text};
    use crate::common::pdf::{MockPdfGenerator, PdfGenerator, PdfTemplates};
    use crate::common::tests::MockAppState;
    use crate::tenant::inventory::model::test_inventory_full_builder;
    use crate::tenant::inventory_movements::dto::print::InventoryMovementPrint;
    use crate::tenant::inventory_movements::model::test_inventory_movement_full_builder;
    use crate::{
        common::config::tests::test_app_config_builder,
        tenant::inventory_movements::{
            self, model::InventoryMovement, repository::MockInventoryMovementsRepository,
        },
    };
    use axum::body::Body;
    use axum::{Router, http::Request};
    use chrono::Utc;
    use mockall::predicate::eq;
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use sqlx::error::{DatabaseError, ErrorKind};
    use std::error::Error;
    use std::fmt::{Debug, Display, Formatter};
    use std::fs::File;
    use std::io::{Read, Write};
    use std::path::Path;
    use tower::ServiceExt;
    use uuid::Uuid;

    pub struct MockDatabaseError;

    impl Error for MockDatabaseError {}

    impl Debug for MockDatabaseError {
        fn fmt(&self, _f: &mut Formatter<'_>) -> std::fmt::Result {
            unimplemented!()
        }
    }
    impl Display for MockDatabaseError {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            write!(
                f,
                "Inventory quantity cannot be negative. Calculated quantity: -50.00 at line 1234"
            )
        }
    }

    impl DatabaseError for MockDatabaseError {
        fn message(&self) -> &str {
            "Inventory quantity cannot be negative. Calculated quantity: -50.00 at line 1234"
        }

        fn as_error(&self) -> &(dyn Error + Send + Sync + 'static) {
            unimplemented!()
        }

        fn as_error_mut(&mut self) -> &mut (dyn Error + Send + Sync + 'static) {
            unimplemented!()
        }

        fn into_error(self: Box<Self>) -> Box<dyn Error + Send + Sync + 'static> {
            unimplemented!()
        }

        fn kind(&self) -> ErrorKind {
            unimplemented!()
        }
        fn is_unique_violation(&self) -> bool {
            unimplemented!()
        }
    }

    #[tokio::test]
    async fn test_get_success() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Some(Uuid::now_v7());
        let tax_id = Uuid::now_v7();
        let created_by_id = Uuid::now_v7();
        let utc_now = Utc::now();

        let inventory_movement = InventoryMovement {
            id: inventory_movement_id,
            inventory_id,
            movement_type: "in".to_string(),
            quantity: "10".parse().unwrap(),
            reference_type: Some("worksheets".to_string()),
            reference_id,
            unit_price: Some("20".parse().unwrap()),
            total_price: Some("30".parse().unwrap()),
            tax_id,
            movement_date: utc_now,
            created_by_id,
            created_at: utc_now,
        };

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_get()
            .times(1)
            .with(eq(inventory_movement_id))
            .returning({
                let inventory_movement = inventory_movement.clone();
                move |_| Ok(inventory_movement.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(None, Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": inventory_movement
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_unauthorized_expired() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_expired_jwt()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_unauthorized_invalid_signature() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_jwt_with_invalid_signature()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_unauthorized_missing() {
        let inventory_movement_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_not_found() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_get()
            .times(1)
            .with(eq(inventory_movement_id))
            .returning(|_| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(None, Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Nem található"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_full_success() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();

        let inventory_movement_full = test_inventory_movement_full_builder()
            .id(inventory_movement_id)
            .build()
            .unwrap();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_get_full()
            .times(1)
            .with(eq(inventory_movement_id))
            .returning({
                let inventory_movement_full = inventory_movement_full.clone();
                move |_| Ok(inventory_movement_full.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(None, Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get_full?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": inventory_movement_full
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_full_unauthorized_expired() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_expired_jwt()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get_full?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_full_unauthorized_invalid_signature() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_jwt_with_invalid_signature()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get_full?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_full_unauthorized_missing() {
        let inventory_movement_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get_full?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }
    #[tokio::test]
    async fn test_get_full_not_found() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_get_full()
            .times(1)
            .with(eq(inventory_movement_id))
            .returning(|_| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(None, Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/get_full?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Nem található"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_list_success() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();
        let paginator_meta = PaginatorMeta {
            page: 1,
            limit: 25,
            total: 100,
        };
        let inventory_movement_full = test_inventory_movement_full_builder()
            .id(inventory_movement_id)
            .build()
            .unwrap();

        let inventory_id = inventory_movement_full.inventory.id;

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_get_paged_by_inventory_id()
            .times(1)
            .with(
                eq(""
                    .parse::<ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>>()
                    .unwrap()),
                eq(inventory_id),
            )
            .returning({
                let inventory_movement_full = inventory_movement_full.clone();
                move |_, _| Ok((paginator_meta, vec![inventory_movement_full.clone()]))
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(None, Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/list?inventory_id={inventory_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": paginator_meta,
            "data": [inventory_movement_full]
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_list_unauthorized_expired() {
        let inventory_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_expired_jwt()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/list?inventory_id={inventory_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_list_unauthorized_invalid_signature() {
        let inventory_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_jwt_with_invalid_signature()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/list?inventory_id={inventory_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_list_unauthorized_missing() {
        let inventory_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/list?inventory_id={inventory_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }
    #[tokio::test]
    async fn test_list_not_found() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_get_paged_by_inventory_id()
            .times(1)
            .withf(|resource_query, _| {
                *resource_query == ""
                .parse::<ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>>()
                .unwrap()
            })
            .returning(|_, _| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(None, Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/list?inventory_id={inventory_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Nem található"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_success() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let created_by_id = Uuid::now_v7();
        let utc_now = Utc::now();
        let inventory_movement = InventoryMovement {
            id: inventory_movement_id,
            inventory_id,
            movement_type: "in".to_string(),
            quantity: "10".parse().unwrap(),
            reference_type: Some("worksheets".to_string()),
            reference_id: Some(reference_id),
            unit_price: Some("20".parse().unwrap()),
            total_price: Some("30".parse().unwrap()),
            tax_id,
            movement_date: utc_now,
            created_by_id,
            created_at: utc_now,
        };

        let user_input_helper = InventoryMovementUserInputHelper {
            id: None,
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };
        let user_input = InventoryMovementUserInput::try_from(user_input_helper.clone()).unwrap();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_insert()
            .times(1)
            .withf({
                let user_input_expected = user_input.clone();
                move |user_input, user_id_inner| {
                    user_input.inventory_id == user_input_expected.inventory_id
                        && user_input.movement_type == user_input_expected.movement_type
                        && user_input.quantity == user_input_expected.quantity
                        && user_input.reference_type == user_input_expected.reference_type
                        && user_input.reference_id == user_input_expected.reference_id
                        && user_input.unit_price == user_input_expected.unit_price
                        && user_input.tax_id == user_input_expected.tax_id
                        && user_id == *user_id_inner
                }
            })
            .returning({
                let inventory_movement = inventory_movement.clone();
                move |_, _| Ok(inventory_movement.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/inventory_movements/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": inventory_movement
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_invalid_user_input() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: None,
            inventory_id: inventory_id.to_string(),
            movement_type: "inn".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/inventory_movements/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let user_input_error = InventoryMovementUserInput::try_from(user_input_helper).unwrap_err();

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Kérjük ellenőrizze a hibás mezőket!",
                "fields": user_input_error
            },
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_invalid_out_of_stock() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: None,
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };
        let user_input = InventoryMovementUserInput::try_from(user_input_helper.clone()).unwrap();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_insert()
            .times(1)
            .withf({
                let user_input_expected = user_input.clone();
                move |user_input, user_id_inner| {
                    user_input.inventory_id == user_input_expected.inventory_id
                        && user_input.movement_type == user_input_expected.movement_type
                        && user_input.quantity == user_input_expected.quantity
                        && user_input.reference_type == user_input_expected.reference_type
                        && user_input.reference_id == user_input_expected.reference_id
                        && user_input.unit_price == user_input_expected.unit_price
                        && user_input.tax_id == user_input_expected.tax_id
                        && user_id == *user_id_inner
                }
            })
            .return_once(move |_, _| {
                Err(RepositoryError::Database(sqlx::Error::Database(
                    Box::new(MockDatabaseError) as Box<dyn DatabaseError>,
                )))
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/inventory_movements/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Nem áll rendelkezésre elegendő készlet a művelet végrehajtásához"
            },
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_unauthorized_expired() {
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: None,
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_expired_jwt()),
            )
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/inventory_movements/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_unauthorized_invalid_signature() {
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: None,
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_jwt_with_invalid_signature()),
            )
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/inventory_movements/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_unauthorized_missing() {
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let user_input_helper = InventoryMovementUserInputHelper {
            id: None,
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let app_state = MockAppState::new();
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/inventory_movements/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_success() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let created_by_id = Uuid::now_v7();
        let utc_now = Utc::now();
        let inventory_movement = InventoryMovement {
            id: inventory_movement_id,
            inventory_id,
            movement_type: "in".to_string(),
            quantity: "10".parse().unwrap(),
            reference_type: Some("worksheets".to_string()),
            reference_id: Some(reference_id),
            unit_price: Some("20".parse().unwrap()),
            total_price: Some("30".parse().unwrap()),
            tax_id,
            movement_date: utc_now,
            created_by_id,
            created_at: utc_now,
        };

        let user_input_helper = InventoryMovementUserInputHelper {
            id: Some(inventory_movement_id.to_string()),
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };
        let user_input = InventoryMovementUserInput::try_from(user_input_helper.clone()).unwrap();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_update()
            .times(1)
            .with(eq(user_input))
            .returning({
                let inventory_movement = inventory_movement.clone();
                move |_| Ok(inventory_movement.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/inventory_movements/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": inventory_movement,
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_invalid_out_of_stock() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: Some(inventory_movement_id.to_string()),
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };
        let user_input = InventoryMovementUserInput::try_from(user_input_helper.clone()).unwrap();

        let mut repo = MockInventoryMovementsRepository::new();
        repo.expect_update()
            .times(1)
            .with(eq(user_input))
            .return_once(move |_| {
                Err(RepositoryError::Database(sqlx::Error::Database(
                    Box::new(MockDatabaseError) as Box<dyn DatabaseError>,
                )))
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/inventory_movements/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Nem áll rendelkezésre elegendő készlet a művelet végrehajtásához"
            },
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_invalid_user_input() {
        let active_tenant_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: None,
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/inventory_movements/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hiba történt az adatok feldolgozása során: Az azonosító megadása kötelező!"
            },
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_unauthorized_expired() {
        let inventory_movement_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: Some(inventory_movement_id.to_string()),
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_expired_jwt()),
            )
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/inventory_movements/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_unauthorized_invalid_signature() {
        let inventory_movement_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: Some(inventory_movement_id.to_string()),
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_jwt_with_invalid_signature()),
            )
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/inventory_movements/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_unauthorized_missing() {
        let inventory_movement_id = Uuid::now_v7();
        let inventory_id = Uuid::now_v7();
        let reference_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();

        let user_input_helper = InventoryMovementUserInputHelper {
            id: Some(inventory_movement_id.to_string()),
            inventory_id: inventory_id.to_string(),
            movement_type: "in".to_string(),
            quantity: "10".to_string(),
            reference_type: "worksheets".to_string(),
            reference_id: reference_id.to_string(),
            unit_price: "20".to_string(),
            tax_id: tax_id.to_string(),
        };

        let app_state = MockAppState::new();
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/inventory_movements/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_invalid_out_of_stock() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();
        let mut repo = MockInventoryMovementsRepository::new();

        repo.expect_delete_by_id()
            .times(1)
            .with(eq(inventory_movement_id))
            .return_once(move |_| {
                Err(RepositoryError::Database(sqlx::Error::Database(
                    Box::new(MockDatabaseError) as Box<dyn DatabaseError>,
                )))
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri(format!(
                "/api/inventory_movements/delete?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Nem áll rendelkezésre elegendő készlet a művelet végrehajtásához"
            },
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_success() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let inventory_movement_id = Uuid::now_v7();
        let mut repo = MockInventoryMovementsRepository::new();

        repo.expect_delete_by_id()
            .times(1)
            .with(eq(inventory_movement_id))
            .returning(move |_| Ok(()));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri(format!(
                "/api/inventory_movements/delete?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": {
                "message": "A készletmozgás törlése sikeresen megtörtént",
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_invalid_user_input() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(Some(user_id), Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri("/api/inventory_movements/delete?uuid=invalid_user_input")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_unauthorized_expired() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_expired_jwt()),
            )
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri(format!(
                "/api/inventory_movements/delete?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_unauthorized_invalid_signature() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_jwt_with_invalid_signature()),
            )
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri(format!(
                "/api/inventory_movements/delete?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_unauthorized_missing() {
        let inventory_movement_id = Uuid::now_v7();

        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri(format!(
                "/api/inventory_movements/delete?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_print_success() {
        // NOTE: Values here must match the values in the snapshot!
        let active_tenant_id = Uuid::now_v7();
        let inventory_movement_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse().unwrap();
        let inventory_id = "ac55ca9c-2cd1-4cdf-8b44-ed4df798c750".parse().unwrap();
        let reference_id = "fd48ade1-a817-431b-8ada-6faea8c9f9dd".parse().unwrap();

        let inventory_movement_full = test_inventory_movement_full_builder()
            .id(inventory_movement_id)
            .reference_id(Some(reference_id))
            .inventory(
                test_inventory_full_builder()
                    .id(inventory_id)
                    .build()
                    .unwrap(),
            )
            .build()
            .unwrap();

        let mut inventory_movements_repo = MockInventoryMovementsRepository::new();
        inventory_movements_repo
            .expect_get_full()
            .times(1)
            .with(eq(inventory_movement_id))
            .returning({
                let inventory_movement_full = inventory_movement_full.clone();
                move |_| Ok(inventory_movement_full.clone())
            });

        let mut app_state = MockAppState::new();
        let inventory_movements_repo = Arc::new(inventory_movements_repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(inventory_movements_repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());

        use crate::tenant::owner_profile::{
            dto::print::PrintWithOwner, model::test_owner_profile_full_builder,
            repository::MockOwnerProfileRepository,
        };
        let owner_profile_full = test_owner_profile_full_builder()
            .id(Uuid::from_u128(0xde6c4563640e483cad2dd47b1c9115b7))
            .build()
            .unwrap();
        let mut owner_profile_repo = MockOwnerProfileRepository::new();
        owner_profile_repo.expect_get_full().times(1).returning({
            let owner_profile_full = owner_profile_full.clone();
            move || Ok(owner_profile_full.clone())
        });
        let owner_profile_repo = Arc::new(owner_profile_repo);
        app_state
            .expect_owner_profile_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(owner_profile_repo.clone()));
        let pdf_gen_payload_expected = PrintWithOwner {
            data: InventoryMovementPrint::from((inventory_movement_full, *TEST_TZ)),
            owner_profile: (owner_profile_full, *TEST_TZ).into(),
        };

        let _m = PDF_GENERATOR_TEST_SYNC.lock();
        let pdf_gen = MockPdfGenerator::gen_pdf_temporary_context();
        pdf_gen
            .expect::<PrintWithOwner<InventoryMovementPrint>>()
            .times(1)
            .with(
                eq(PdfTemplates::InventoryMovementView),
                eq(pdf_gen_payload_expected),
            )
            .returning(|template, payload| {
                Ok(PdfGenerator::gen_pdf_temporary(template, payload).unwrap())
            });

        let request = Request::builder()
            .header(
                "Authorization",
                format!(
                    "Bearer {}",
                    generate_valid_jwt(None, Some(active_tenant_id))
                ),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/print?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let snapshot_path = Path::new("testing/pdf/snapshots/inventory_movements_test.pdf");
        let mut file = File::open(snapshot_path).unwrap();
        let mut snapshot = vec![];
        file.read_to_end(&mut snapshot).unwrap();

        let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec();
        let test_result_path = Path::new("testing/pdf/test_results/inventory_movements_test.pdf");
        let mut file = File::create(test_result_path).unwrap();
        file.write_all(&body_bytes).unwrap();

        assert_eq!(
            extract_pdf_text(&body_bytes).unwrap(),
            extract_pdf_text(&snapshot).unwrap()
        );
    }

    #[tokio::test]
    async fn test_print_unauthorized_expired() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());

        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_expired_jwt()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/print?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_print_unauthorized_invalid_signature() {
        let inventory_movement_id = Uuid::now_v7();

        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());

        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_jwt_with_invalid_signature()),
            )
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/print?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hozzáférés megtagadva!"
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_print_unauthorized_missing() {
        let inventory_movement_id = Uuid::now_v7();

        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!(
                "/api/inventory_movements/print?uuid={inventory_movement_id}"
            ))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(inventory_movements::routes::routes(Arc::new(
                MockAppState::new(),
            ))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }
}
