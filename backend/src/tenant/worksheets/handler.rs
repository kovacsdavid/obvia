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
use crate::common::extractors::{ClientContext, UserInput};
use crate::common::handler::{HandlerResult, MapToAppError};
use crate::common::query_parser::{CommonRawQuery, ResourceQuery};
use crate::common::service::BaseService;
use crate::manager::auth::middleware::AuthenticatedUser;
use crate::tenant::worksheets::dto::user_input::{WorksheetUserInput, WorksheetUserInputHelper};
use crate::tenant::worksheets::service::WorksheetService;
use crate::tenant::worksheets::types::worksheet::{WorksheetFilterBy, WorksheetOrderBy};
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use tracing::instrument;

#[utoipa::path(
    get, path = "/api/worksheets/get_full", tag = "Worksheets",
    summary = "Get a worksheet with full details",
    params(("uuid" = uuid::Uuid, Query, description = "Worksheet ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Full worksheet", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::worksheets::model::WorksheetFull>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Worksheet not found")
    )
)]
#[instrument(name = "obvia::tenant::worksheets::handler::get_full", skip(app_state))]
pub async fn get_full<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    let result = (service.get_full(payload.uuid).await)
        .map_to_app_error(app_state.as_ref())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(app_state.as_ref())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/worksheets/get", tag = "Worksheets",
    summary = "Get a worksheet",
    params(("uuid" = uuid::Uuid, Query, description = "Worksheet ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Worksheet", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::worksheets::model::Worksheet>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Worksheet not found")
    )
)]
#[instrument(name = "obvia::tenant::worksheets::handler::get", skip(app_state))]
pub async fn get<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    let result = (service.get(payload.uuid).await)
        .map_to_app_error(app_state.as_ref())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(app_state.as_ref())
    .await?
    .into_response())
}

#[utoipa::path(
    put, path = "/api/worksheets/update", tag = "Worksheets",
    summary = "Update a worksheet",
    request_body = WorksheetUserInputHelper,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Worksheet updated", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::worksheets::model::Worksheet>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Worksheet not found"),
        (status = 422, description = "Invalid input")
    )
)]
#[instrument(name = "obvia::tenant::worksheets::handler::update", skip(app_state))]
pub async fn update<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    UserInput(user_input, _): UserInput<WorksheetUserInput, WorksheetUserInputHelper>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    let result = (service.update(&user_input).await)
        .map_to_app_error(app_state.as_ref())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(app_state.as_ref())
    .await?
    .into_response())
}

#[utoipa::path(
    delete, path = "/api/worksheets/delete", tag = "Worksheets",
    summary = "Delete a worksheet",
    params(("uuid" = uuid::Uuid, Query, description = "Worksheet ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Worksheet deleted", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::common::dto::SimpleMessageResponse>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Worksheet not found")
    )
)]
#[instrument(name = "obvia::tenant::worksheets::handler::delete", skip(app_state))]
pub async fn delete<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    (service.delete(payload.uuid).await)
        .map_to_app_error(app_state.as_ref())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(SimpleMessageResponse::new(
            "A munkalap törlése sikeresen megtörtént",
        ))
        .build())
    .map_to_app_error(app_state.as_ref())
    .await?
    .into_response())
}

#[utoipa::path(
    post, path = "/api/worksheets/create", tag = "Worksheets",
    summary = "Create a worksheet",
    request_body = WorksheetUserInputHelper,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Worksheet created", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::worksheets::model::Worksheet>),
        (status = 401, description = "Authentication required"),
        (status = 409, description = "Worksheet already exists"),
        (status = 422, description = "Invalid input")
    )
)]
#[instrument(name = "obvia::tenant::worksheets::handler::create", skip(app_state))]
pub async fn create<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    UserInput(user_input, _): UserInput<WorksheetUserInput, WorksheetUserInputHelper>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    let result = (service.insert(&user_input).await)
        .map_to_app_error(app_state.as_ref())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::CREATED)
        .data(result)
        .build())
    .map_to_app_error(app_state.as_ref())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/worksheets/select_list", tag = "Worksheets",
    summary = "Get worksheet select-list items",
    params(("list" = Option<String>, Query, description = "Select-list type")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Select-list items", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, Vec<crate::common::model::SelectOption>>),
        (status = 401, description = "Authentication required")
    )
)]
#[instrument(
    name = "obvia::tenant::worksheets::handler::select_list",
    skip(app_state)
)]
pub async fn select_list<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    Query(payload): Query<HashMap<String, String>>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    let list_type = payload
        .get("list")
        .cloned()
        .unwrap_or(String::from("missing_list"));

    let result = (service.get_select_list_items(&list_type).await)
        .map_to_app_error(app_state.as_ref())
        .await?;
    Ok((SuccessResponseBuilder::<EmptyType, _>::new()
        .status_code(StatusCode::OK)
        .data(result)
        .build())
    .map_to_app_error(app_state.as_ref())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/worksheets/list", tag = "Worksheets",
    summary = "List worksheets",
    params(("q" = Option<String>, Query, description = "Optional filtering, ordering, and paging expression")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Page of worksheets", body = crate::common::dto::SuccessResponse<crate::common::dto::PaginatorMeta, Vec<crate::tenant::worksheets::model::WorksheetFull>>),
        (status = 401, description = "Authentication required")
    )
)]
#[instrument(name = "obvia::tenant::worksheets::handler::list", skip(app_state))]
pub async fn list<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    Query(payload): Query<CommonRawQuery>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    let resource_query =
        (ResourceQuery::<WorksheetOrderBy, WorksheetFilterBy>::from_str(payload.q()))
            .map_to_app_error(app_state.as_ref())
            .await?;
    let (meta, data) = (service.get_paged(&resource_query).await)
        .map_to_app_error(app_state.as_ref())
        .await?;
    Ok((SuccessResponseBuilder::new()
        .status_code(StatusCode::OK)
        .meta(meta)
        .data(data)
        .build())
    .map_to_app_error(app_state.as_ref())
    .await?
    .into_response())
}

#[utoipa::path(
    get, path = "/api/worksheets/print", tag = "Worksheets",
    summary = "Print a worksheet as PDF",
    params(("uuid" = uuid::Uuid, Query, description = "Worksheet ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "PDF document", body = crate::common::api_docs::PdfDocument, content_type = "application/pdf", headers(("Content-Disposition" = String))),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Worksheet not found")
    )
)]
#[instrument(name = "obvia::tenant::worksheets::handler::print", skip(app_state))]
pub async fn print<A: AppStateInterface>(
    AuthenticatedUser(claims): AuthenticatedUser,
    State(app_state): State<Arc<A>>,
    _client_context: ClientContext,
    Query(payload): Query<UuidParam>,
) -> HandlerResult {
    let service = BaseService::new(Some(&claims), app_state.clone());
    let pdf = (service.print(payload.uuid).await)
        .map_to_app_error(app_state.as_ref())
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
    use crate::tenant::address::model::test_address_full_builder;
    use crate::tenant::customers::model::test_customer_full_builder;
    use crate::tenant::inventory::model::test_inventory_full_builder;
    use crate::tenant::inventory_movements::model::test_inventory_movement_full_builder;
    use crate::tenant::inventory_movements::repository::MockInventoryMovementsRepository;
    use crate::tenant::owner_profile::model::test_owner_profile_full_builder;
    use crate::tenant::owner_profile::repository::MockOwnerProfileRepository;
    use crate::tenant::products::model::test_product_full_builder;
    use crate::tenant::services::model::test_service_full_builder;
    use crate::tenant::tasks::model::test_task_full_builder;
    use crate::tenant::tasks::repository::MockTasksRepository;
    use crate::tenant::warehouses::model::test_warehouse_full_builder;
    use crate::tenant::worksheets::dto::print::WorksheetPrint;
    use crate::tenant::worksheets::model::test_worksheet_builder;
    use crate::tenant::worksheets::model::test_worksheet_full_builder;
    use crate::{
        common::config::tests::test_app_config_builder,
        tenant::worksheets::{self, repository::MockWorksheetsRepository},
    };
    use axum::body::Body;
    use axum::{Router, http::Request};
    use mockall::predicate::eq;
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use std::fs::File;
    use std::io::{Read, Write};
    use std::path::Path;
    use tower::ServiceExt;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_get_success() {
        let active_tenant_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();
        let worksheet = test_worksheet_builder().id(worksheet_id).build().unwrap();

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_get()
            .times(1)
            .with(eq(worksheet_id))
            .returning({
                let worksheet = worksheet.clone();
                move |_| Ok(worksheet.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri(format!("/api/worksheets/get?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": worksheet
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_unauthorized_expired() {
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/get?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/get?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!("/api/worksheets/get?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_get()
            .times(1)
            .with(eq(worksheet_id))
            .returning(|_| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri(format!("/api/worksheets/get?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let worksheet_full = test_worksheet_full_builder()
            .id(worksheet_id)
            .build()
            .unwrap();

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_get_full()
            .times(1)
            .with(eq(worksheet_id))
            .returning({
                let worksheet_full = worksheet_full.clone();
                move |_| Ok(worksheet_full.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri(format!("/api/worksheets/get_full?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": worksheet_full,
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_full_unauthorized_expired() {
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/get_full?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/get_full?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!("/api/worksheets/get_full?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_get_full()
            .times(1)
            .with(eq(worksheet_id))
            .returning(|_| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri(format!("/api/worksheets/get_full?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let paginator_meta = PaginatorMeta {
            page: 1,
            limit: 25,
            total: 100,
        };
        let worksheet_full = test_worksheet_full_builder()
            .id(worksheet_id)
            .build()
            .unwrap();

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_get_paged()
            .times(1)
            .with(eq(""
                .parse::<ResourceQuery<WorksheetOrderBy, WorksheetFilterBy>>()
                .unwrap()))
            .returning({
                let worksheet_full = worksheet_full.clone();
                move |_| Ok((paginator_meta, vec![worksheet_full.clone()]))
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri("/api/worksheets/list")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": paginator_meta,
            "data": [worksheet_full]
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_list_unauthorized_expired() {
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
            .uri("/api/worksheets/list")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
            .uri("/api/worksheets/list")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri("/api/worksheets/list")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_get_paged()
            .times(1)
            .with(eq(""
                .parse::<ResourceQuery<WorksheetOrderBy, WorksheetFilterBy>>()
                .unwrap()))
            .returning(|_| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri("/api/worksheets/list")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let customer_id = Uuid::now_v7();
        let worksheet = test_worksheet_builder().build().unwrap();

        let user_input_helper = WorksheetUserInputHelper {
            id: None,
            description: "".to_string(),
            customer_id: customer_id.to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
        };
        let user_input = WorksheetUserInput::try_from(user_input_helper.clone()).unwrap();

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_insert()
            .times(1)
            .withf({
                let user_input_expected = user_input.clone();
                move |user_input, user_id_inner| {
                    user_input.description == user_input_expected.description
                        && user_input.customer_id == user_input_expected.customer_id
                        && user_input.project_id == user_input_expected.project_id
                        && user_input.status == user_input_expected.status
                        && user_id == *user_id_inner
                }
            })
            .returning({
                let worksheet = worksheet.clone();
                move |_, _| Ok(worksheet.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri("/api/worksheets/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": worksheet
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_invalid_user_input() {
        let active_tenant_id = Uuid::now_v7();
        let customer_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let user_input_helper = WorksheetUserInputHelper {
            id: None,
            description: "".to_string(),
            customer_id: customer_id.to_string(),
            project_id: "".to_string(),
            status: "activee".to_string(),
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
            .uri("/api/worksheets/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let user_input_error = WorksheetUserInput::try_from(user_input_helper).unwrap_err();

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Kérjük ellenőrizze a hibás mezőket!",
                "fields": user_input_error
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_unauthorized_expired() {
        let user_input_helper = WorksheetUserInputHelper {
            id: None,
            description: "".to_string(),
            customer_id: Uuid::now_v7().to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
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
            .uri("/api/worksheets/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let user_input_helper = WorksheetUserInputHelper {
            id: None,
            description: "".to_string(),
            customer_id: Uuid::now_v7().to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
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
            .uri("/api/worksheets/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let user_input_helper = WorksheetUserInputHelper {
            id: None,
            description: "".to_string(),
            customer_id: Uuid::now_v7().to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
        };

        let app_state = MockAppState::new();
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/worksheets/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let customer_id = Uuid::now_v7();
        let worksheet = test_worksheet_builder().id(worksheet_id).build().unwrap();

        let user_input_helper = WorksheetUserInputHelper {
            id: Some(worksheet_id.to_string()),
            description: "".to_string(),
            customer_id: customer_id.to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
        };
        let user_input = WorksheetUserInput::try_from(user_input_helper.clone()).unwrap();

        let mut repo = MockWorksheetsRepository::new();
        repo.expect_update()
            .times(1)
            .with(eq(user_input))
            .returning({
                let worksheet = worksheet.clone();
                move |_| Ok(worksheet.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri("/api/worksheets/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": worksheet
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_invalid_user_input() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let user_input_helper = WorksheetUserInputHelper {
            id: None,
            description: "".to_string(),
            customer_id: Uuid::now_v7().to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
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
            .uri("/api/worksheets/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Hiba történt az adatok feldolgozása során: Az azonosító megadása kötelező!"
            }
        });

        assert_eq!(response_body, expected_body);
    }
    #[tokio::test]
    async fn test_update_unauthorized_expired() {
        let worksheet_id = Uuid::now_v7();
        let user_input_helper = WorksheetUserInputHelper {
            id: Some(worksheet_id.to_string()),
            description: "".to_string(),
            customer_id: Uuid::now_v7().to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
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
            .uri("/api/worksheets/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let user_input_helper = WorksheetUserInputHelper {
            id: Some(worksheet_id.to_string()),
            description: "".to_string(),
            customer_id: Uuid::now_v7().to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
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
            .uri("/api/worksheets/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let user_input_helper = WorksheetUserInputHelper {
            id: Some(worksheet_id.to_string()),
            description: "".to_string(),
            customer_id: Uuid::now_v7().to_string(),
            project_id: "".to_string(),
            status: "open".to_string(),
        };

        let app_state = MockAppState::new();
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/worksheets/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }
    #[tokio::test]
    async fn test_delete_success() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();
        let mut repo = MockWorksheetsRepository::new();

        repo.expect_delete_by_id()
            .times(1)
            .with(eq(worksheet_id))
            .returning(move |_| Ok(()));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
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
            .uri(format!("/api/worksheets/delete?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": {
                "message": "A munkalap törlése sikeresen megtörtént"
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
            .uri("/api/worksheets/delete?uuid=invalid_user_input")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_unauthorized_expired() {
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/delete?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/delete?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri(format!("/api/worksheets/delete?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_print_success() {
        let active_tenant_id = Uuid::now_v7();
        let worksheet_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse().unwrap();
        let customer_id = "de6c4563-640e-483c-ad2d-d47b1c9115b7".parse().unwrap();

        let worksheet_full = test_worksheet_full_builder()
            .id(worksheet_id)
            .customer(
                test_customer_full_builder()
                    .id(customer_id)
                    .build()
                    .unwrap(),
            )
            .build()
            .unwrap();

        let mut worksheets_repo = MockWorksheetsRepository::new();
        worksheets_repo
            .expect_get_full()
            .times(1)
            .with(eq(worksheet_id))
            .returning({
                let worksheet_full = worksheet_full.clone();
                move |_| Ok(worksheet_full.clone())
            });

        let mut tasks = vec![];

        for task_nr in 1..=3 {
            tasks.push(
                test_task_full_builder()
                    .service(
                        test_service_full_builder()
                            .name(format!("Test task {task_nr}"))
                            .build()
                            .unwrap(),
                    )
                    .build()
                    .unwrap(),
            );
        }

        let mut materials = vec![];

        for material_nr in 1..=2 {
            materials.push(
                test_inventory_movement_full_builder()
                    .inventory(
                        test_inventory_full_builder()
                            .product(
                                test_product_full_builder()
                                    .name(format!("Test material {material_nr}"))
                                    .build()
                                    .unwrap(),
                            )
                            .warehouse(test_warehouse_full_builder().build().unwrap())
                            .build()
                            .unwrap(),
                    )
                    .build()
                    .unwrap(),
            );
        }

        let mut tasks_repo = MockTasksRepository::new();
        tasks_repo
            .expect_get_full_by_worksheet_id_archive()
            .times(1)
            .with(eq(worksheet_id))
            .returning({
                let tasks = tasks.clone();
                move |_| Ok(tasks.clone())
            });
        let mut inventory_movements_repo = MockInventoryMovementsRepository::new();
        inventory_movements_repo
            .expect_get_full_vec_by_worksheet_id()
            .times(1)
            .with(eq(worksheet_id))
            .returning({
                let materials = materials.clone();
                move |_| Ok(materials.clone())
            });

        let mut owner_profile_repo = MockOwnerProfileRepository::new();
        let owner_profile_full = test_owner_profile_full_builder()
            .billing_address(Some(test_address_full_builder().build().unwrap()))
            .build()
            .unwrap();
        owner_profile_repo.expect_get_full().times(1).returning({
            let owner_profile_full = owner_profile_full.clone();
            move || Ok(owner_profile_full.clone())
        });

        let mut app_state = MockAppState::new();
        let worksheets_repo = Arc::new(worksheets_repo);
        let tasks_repo = Arc::new(tasks_repo);
        let inventory_movements_repo = Arc::new(inventory_movements_repo);
        let owner_profile_repo = Arc::new(owner_profile_repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_worksheets_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(worksheets_repo.clone()));
        app_state
            .expect_tasks_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(tasks_repo.clone()));
        app_state
            .expect_inventory_movements_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(inventory_movements_repo.clone()));
        app_state
            .expect_owner_profile_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(owner_profile_repo.clone()));
        app_state
            .expect_config()
            .times(1)
            .return_const(test_config.clone());

        let pdf_gen_payload_expected = WorksheetPrint::try_from((
            worksheet_full,
            tasks,
            materials,
            owner_profile_full,
            *TEST_TZ,
        ))
        .unwrap();

        let _m = PDF_GENERATOR_TEST_SYNC.lock();
        let pdf_gen = MockPdfGenerator::gen_pdf_temporary_context();
        pdf_gen
            .expect::<WorksheetPrint>()
            .times(1)
            .with(
                eq(PdfTemplates::WorksheetView),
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
            .uri(format!("/api/worksheets/print?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let snapshot_path = Path::new("testing/pdf/snapshots/worksheets_test.pdf");
        let mut file = File::open(snapshot_path).unwrap();
        let mut snapshot = vec![];
        file.read_to_end(&mut snapshot).unwrap();

        let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec();
        let test_result_path = Path::new("testing/pdf/test_results/worksheets_test.pdf");
        let mut file = File::create(test_result_path).unwrap();
        file.write_all(&body_bytes).unwrap();

        assert_eq!(
            extract_pdf_text(&body_bytes).unwrap(),
            extract_pdf_text(&snapshot).unwrap()
        );
    }

    #[tokio::test]
    async fn test_print_unauthorized_expired() {
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/print?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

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
            .uri(format!("/api/worksheets/print?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();

        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!("/api/worksheets/print?uuid={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(worksheets::routes::routes(Arc::new(MockAppState::new()))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }
}
