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
use crate::common::extractors::{AuthenticatedService, ClientContext, UserInput};
use crate::common::handler::{HandlerResult, MapToAppError};
use crate::common::query_parser::ResourceQuery;
use crate::tenant::tasks::dto::user_input::{TaskUserInput, TaskUserInputHelper};
use crate::tenant::tasks::service::TaskService;
use crate::tenant::tasks::types::task::{TaskFilterBy, TaskOrderBy};
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use std::collections::HashMap;
use std::str::FromStr;
use tracing::instrument;
use uuid::Uuid;

#[utoipa::path(
    get, path = "/api/tasks/get_full", tag = "Tasks",
    summary = "Get a task with full details",
    params(("uuid" = uuid::Uuid, Query, description = "Task ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Full task", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::tasks::model::TaskFull>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Task not found")
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::get_full", skip(service))]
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
    get, path = "/api/tasks/get", tag = "Tasks",
    summary = "Get a task",
    params(("uuid" = uuid::Uuid, Query, description = "Task ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Task", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::tasks::model::Task>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Task not found")
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::get", skip(service))]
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
    put, path = "/api/tasks/update", tag = "Tasks",
    summary = "Update a task",
    request_body = TaskUserInputHelper,
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Task updated", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::tasks::model::Task>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Task not found"),
        (status = 422, description = "Invalid input")
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::update", skip(service))]
pub async fn update<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    UserInput(user_input, _): UserInput<TaskUserInput, TaskUserInputHelper>,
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
    delete, path = "/api/tasks/delete", tag = "Tasks",
    summary = "Delete a task",
    params(("uuid" = uuid::Uuid, Query, description = "Task ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Task deleted", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::common::dto::SimpleMessageResponse>),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Task not found")
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::delete", skip(service))]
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
            "A feladat törlése sikeresen megtörtént",
        ))
        .build())
    .map_to_app_error(service.app_state())
    .await?
    .into_response())
}

#[utoipa::path(
    post, path = "/api/tasks/create", tag = "Tasks",
    summary = "Create a task",
    request_body = TaskUserInputHelper,
    security(("bearer_auth" = [])),
    responses(
        (status = 201, description = "Task created", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, crate::tenant::tasks::model::Task>),
        (status = 401, description = "Authentication required"),
        (status = 409, description = "Task already exists"),
        (status = 422, description = "Invalid input")
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::create", skip(service))]
pub async fn create<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    UserInput(user_input, _): UserInput<TaskUserInput, TaskUserInputHelper>,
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
    get, path = "/api/tasks/select_list", tag = "Tasks",
    summary = "Get task select-list items",
    params(("list" = Option<String>, Query, description = "Select-list type")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Select-list items", body = crate::common::dto::SuccessResponse<crate::common::dto::EmptyType, Vec<crate::common::model::SelectOption>>),
        (status = 401, description = "Authentication required")
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::select_list", skip(service))]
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
    get, path = "/api/tasks/list", tag = "Tasks",
    summary = "List tasks",
    params(
        (
            "worksheet_id" = Option<Uuid>,
            Query,
            description = "Optional filter by worksheet_id"
        ),
        (
            "q" = Option<String>,
            Query,
            description = "Optional filtering, ordering, and paging expression"
        )
    ),
    security(("bearer_auth" = [])),
    responses(
        (
            status = 200,
            description = "Page of tasks",
            body = crate::common::dto::SuccessResponse<
                crate::common::dto::PaginatorMeta,
                Vec<crate::tenant::tasks::model::TaskFull>
            >
        ),
        (
            status = 401,
            description = "Authentication required"
        )
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::list", skip(service))]
pub async fn list<A: AppStateInterface>(
    AuthenticatedService(service): AuthenticatedService<A>,
    _client_context: ClientContext,
    Query(payload): Query<HashMap<String, String>>,
) -> HandlerResult {
    let resource_query = (ResourceQuery::<TaskOrderBy, TaskFilterBy>::from_str(
        payload.get("q").map_or("", |v| v.as_str()),
    ))
    .map_to_app_error(service.app_state())
    .await?;
    let worksheet_id = match payload.get("worksheet_id") {
        Some(worksheet_id) => Some(
            worksheet_id
                .parse::<Uuid>()
                .map_to_app_error(service.app_state())
                .await?,
        ),
        None => None,
    };
    let (meta, data) = (service.get_paged(worksheet_id, &resource_query).await)
        .map_to_app_error(service.app_state())
        .await?;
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
    get, path = "/api/tasks/print", tag = "Tasks",
    summary = "Print a task as PDF",
    params(("uuid" = uuid::Uuid, Query, description = "Task ID")),
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "PDF document", body = crate::common::api_docs::PdfDocument, content_type = "application/pdf", headers(("Content-Disposition" = String))),
        (status = 401, description = "Authentication required"),
        (status = 404, description = "Task not found")
    )
)]
#[instrument(name = "obvia::tenant::tasks::handler::print", skip(service))]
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
    use crate::tenant::tasks::dto::print::TaskPrint;
    use crate::tenant::tasks::model::test_task_full_builder;
    use crate::{
        common::config::tests::test_app_config_builder,
        tenant::tasks::{self, model::Task, repository::MockTasksRepository},
    };
    use axum::body::Body;
    use axum::{Router, http::Request};
    use chrono::{Duration, Utc};
    use mockall::predicate::eq;
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use std::fs::File;
    use std::io::{Read, Write};
    use std::path::Path;
    use std::sync::Arc;
    use tower::ServiceExt;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_get_success() {
        let active_tenant_id = Uuid::now_v7();
        let task_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let created_by_id = Uuid::now_v7();
        let utc_now = Utc::now();
        let task = Task {
            id: task_id,
            worksheet_id,
            service_id,
            currency_code: "HUF".to_string(),
            quantity: None,
            price: None,
            tax_id,
            created_by_id,
            status: "active".to_string(),
            priority: Some("normal".to_string()),
            due_date: Some(utc_now + Duration::weeks(1)),
            created_at: utc_now,
            updated_at: utc_now,
            deleted_at: None,
            description: None,
        };

        let mut repo = MockTasksRepository::new();
        repo.expect_get().times(1).with(eq(task_id)).returning({
            let task = task.clone();
            move |_| Ok(task.clone())
        });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri(format!("/api/tasks/get?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": task,
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_unauthorized_expired() {
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/get?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/get?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!("/api/tasks/get?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

        let mut repo = MockTasksRepository::new();
        repo.expect_get()
            .times(1)
            .with(eq(task_id))
            .returning(|_| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri(format!("/api/tasks/get?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let task_full = test_task_full_builder().id(task_id).build().unwrap();

        let mut repo = MockTasksRepository::new();
        repo.expect_get_full()
            .times(1)
            .with(eq(task_id))
            .returning({
                let task_full = task_full.clone();
                move |_| Ok(task_full.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri(format!("/api/tasks/get_full?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": task_full
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_get_full_without_active_tenant() {
        let task_id = Uuid::now_v7();
        let mut app_state = MockAppState::new();
        let test_config = test_app_config_builder().build().unwrap();
        app_state.expect_config().times(1).return_const(test_config);
        let request = Request::builder()
            .header(
                "Authorization",
                format!("Bearer {}", generate_valid_jwt(None, None)),
            )
            .method("GET")
            .uri(format!("/api/tasks/get_full?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(
            extract_json_response(response).await,
            json!({"error": {"message": "Hozzáférés megtagadva!"}})
        );
    }

    #[tokio::test]
    async fn test_get_full_unauthorized_expired() {
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/get_full?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/get_full?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!("/api/tasks/get_full?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

        let mut repo = MockTasksRepository::new();
        repo.expect_get_full()
            .times(1)
            .with(eq(task_id))
            .returning(|_| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri(format!("/api/tasks/get_full?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();
        let paginator_meta = PaginatorMeta {
            page: 1,
            limit: 25,
            total: 100,
        };
        let task_full = test_task_full_builder().id(task_id).build().unwrap();

        let mut repo = MockTasksRepository::new();
        repo.expect_get_paged()
            .times(1)
            .with(
                eq(Some(worksheet_id)),
                eq(""
                    .parse::<ResourceQuery<TaskOrderBy, TaskFilterBy>>()
                    .unwrap()),
            )
            .returning({
                let task_full = task_full.clone();
                move |_, _| Ok((paginator_meta, vec![task_full.clone()]))
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri(format!("/api/tasks/list?worksheet_id={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": paginator_meta,
            "data": [task_full]
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_list_unauthorized_expired() {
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
            .uri(format!("/api/tasks/list?worksheet_id={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
            .uri(format!("/api/tasks/list?worksheet_id={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let worksheet_id = Uuid::now_v7();
        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!("/api/tasks/list?worksheet_id={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }
    #[tokio::test]
    async fn test_list_not_found() {
        let worksheet_id = Uuid::now_v7();
        let active_tenant_id = Uuid::now_v7();

        let mut repo = MockTasksRepository::new();
        repo.expect_get_paged()
            .times(1)
            .with(
                eq(Some(worksheet_id)),
                eq(""
                    .parse::<ResourceQuery<TaskOrderBy, TaskFilterBy>>()
                    .unwrap()),
            )
            .returning(|_, _| Err(RepositoryError::Database(sqlx::Error::RowNotFound)));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri(format!("/api/tasks/list?worksheet_id={worksheet_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();
        let created_by_id = Uuid::now_v7();
        let utc_now = Utc::now();

        let user_input_helper = TaskUserInputHelper {
            id: None,
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
        };
        let user_input = TaskUserInput::try_from(user_input_helper.clone()).unwrap();
        let task = Task {
            id: task_id,
            worksheet_id,
            service_id,
            currency_code: "HUF".to_string(),
            quantity: None,
            price: None,
            tax_id,
            created_by_id,
            status: "in_progress".to_string(),
            priority: Some("normal".to_string()),
            due_date: None,
            created_at: utc_now,
            updated_at: utc_now,
            deleted_at: None,
            description: None,
        };

        let mut repo = MockTasksRepository::new();
        repo.expect_insert()
            .times(1)
            .withf({
                let user_input_expected = user_input.clone();
                move |user_input, user_id_inner| {
                    user_input.worksheet_id == user_input_expected.worksheet_id
                        && user_input.service_id == user_input_expected.service_id
                        && user_input.currency_code == user_input_expected.currency_code
                        && user_input.quantity == user_input_expected.quantity
                        && user_input.price == user_input_expected.price
                        && user_input.tax_id == user_input_expected.tax_id
                        && user_input.status == user_input_expected.status
                        && user_input.priority == user_input_expected.priority
                        && user_input.due_date == user_input_expected.due_date
                        && user_input.description == user_input_expected.description
                        && user_id == *user_id_inner
                }
            })
            .returning({
                let task = task.clone();
                move |_, _| Ok(task.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri("/api/tasks/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": task
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_invalid_user_input() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: None,
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "invalid".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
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
            .uri("/api/tasks/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let user_input_error = TaskUserInput::try_from(user_input_helper).unwrap_err();
        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "error": {
                "message": "Kérjük ellenőrizze a hibás mezőket!",
                "fields": user_input_error,
            }
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_create_unauthorized_expired() {
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: None,
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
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
            .uri("/api/tasks/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: None,
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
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
            .uri("/api/tasks/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: None,
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
        };

        let app_state = MockAppState::new();
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("POST")
            .uri("/api/tasks/create")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();
        let created_by_id = Uuid::now_v7();
        let utc_now = Utc::now();
        let task = Task {
            id: task_id,
            worksheet_id,
            service_id,
            currency_code: "HUF".to_string(),
            quantity: None,
            price: None,
            tax_id,
            created_by_id,
            status: "in_progress".to_string(),
            priority: Some("normal".to_string()),
            due_date: Some(utc_now + Duration::weeks(1)),
            created_at: utc_now,
            updated_at: utc_now,
            deleted_at: None,
            description: None,
        };

        let user_input_helper = TaskUserInputHelper {
            id: Some(task_id.to_string()),
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
        };
        let user_input = TaskUserInput::try_from(user_input_helper.clone()).unwrap();

        let mut repo = MockTasksRepository::new();
        repo.expect_update()
            .times(1)
            .with(eq(user_input))
            .returning({
                let task = task.clone();
                move |_| Ok(task.clone())
            });

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri("/api/tasks/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": task
        });

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_update_invalid_user_input() {
        let active_tenant_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: None,
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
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
            .uri("/api/tasks/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: Some(task_id.to_string()),
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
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
            .uri("/api/tasks/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: Some(task_id.to_string()),
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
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
            .uri("/api/tasks/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let service_id = Uuid::now_v7();
        let tax_id = Uuid::now_v7();
        let worksheet_id = Uuid::now_v7();

        let user_input_helper = TaskUserInputHelper {
            id: Some(task_id.to_string()),
            worksheet_id: worksheet_id.to_string(),
            service_id: service_id.to_string(),
            currency_code: "HUF".to_string(),
            quantity: "".to_string(),
            price: "".to_string(),
            tax_id: tax_id.to_string(),
            status: "in_progress".to_string(),
            priority: "normal".to_string(),
            due_date: "".to_string(),
            description: "".to_string(),
        };

        let app_state = MockAppState::new();
        let payload = serde_json::to_string(&user_input_helper).unwrap();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("PUT")
            .uri("/api/tasks/update")
            .body(Body::from(payload))
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();
        let mut repo = MockTasksRepository::new();

        repo.expect_delete_by_id()
            .times(1)
            .with(eq(task_id))
            .returning(move |_| Ok(()));

        let mut app_state = MockAppState::new();
        let repo = Arc::new(repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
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
            .uri(format!("/api/tasks/delete?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({
            "meta": null,
            "data": {
                "message": "A feladat törlése sikeresen megtörtént"
            },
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
            .uri("/api/tasks/delete?uuid=invalid_user_input")
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }

    #[tokio::test]
    async fn test_delete_unauthorized_expired() {
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/delete?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/delete?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

        let app_state = MockAppState::new();
        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("DELETE")
            .uri(format!("/api/tasks/delete?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse().unwrap();

        let task_full = test_task_full_builder().id(task_id).build().unwrap();

        let mut tasks_repo = MockTasksRepository::new();
        tasks_repo
            .expect_get_full()
            .times(1)
            .with(eq(task_id))
            .returning({
                let task_full = task_full.clone();
                move |_| Ok(task_full.clone())
            });

        let mut app_state = MockAppState::new();
        let tasks_repo = Arc::new(tasks_repo);
        let test_config = test_app_config_builder().build().unwrap();
        app_state
            .expect_tasks_repo()
            .with(eq(active_tenant_id))
            .times(1)
            .returning(move |_| Ok(tasks_repo.clone()));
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
            data: TaskPrint::from((task_full, *TEST_TZ)),
            owner_profile: (owner_profile_full, *TEST_TZ).into(),
        };

        let _m = PDF_GENERATOR_TEST_SYNC.lock();
        let pdf_gen = MockPdfGenerator::gen_pdf_temporary_context();
        pdf_gen
            .expect::<PrintWithOwner<TaskPrint>>()
            .times(1)
            .with(eq(PdfTemplates::TaskView), eq(pdf_gen_payload_expected))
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
            .uri(format!("/api/tasks/print?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let snapshot_path = Path::new("testing/pdf/snapshots/tasks_test.pdf");
        let mut file = File::open(snapshot_path).unwrap();
        let mut snapshot = vec![];
        file.read_to_end(&mut snapshot).unwrap();

        let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec();
        let test_result_path = Path::new("testing/pdf/test_results/tasks_test.pdf");
        let mut file = File::create(test_result_path).unwrap();
        file.write_all(&body_bytes).unwrap();

        assert_eq!(
            extract_pdf_text(&body_bytes).unwrap(),
            extract_pdf_text(&snapshot).unwrap()
        );
    }

    #[tokio::test]
    async fn test_print_unauthorized_expired() {
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/print?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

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
            .uri(format!("/api/tasks/print?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(app_state))),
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
        let task_id = Uuid::now_v7();

        let request = Request::builder()
            .header("Content-Type", "application/json")
            .method("GET")
            .uri(format!("/api/tasks/print?uuid={task_id}"))
            .body("".to_string())
            .unwrap();

        let app = Router::new().nest(
            "/api",
            Router::new().merge(tasks::routes::routes(Arc::new(MockAppState::new()))),
        );

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let response_body = extract_json_response(response).await;
        let expected_body = json!({});

        assert_eq!(response_body, expected_body);
    }
}
