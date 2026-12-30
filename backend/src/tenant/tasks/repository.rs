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

use std::collections::HashMap;

use crate::common::dto::PaginatorMeta;
use crate::common::error::{RepositoryError, RepositoryResult};
use crate::common::query_parser::{Filtering, Ordering, ResourceQuery};
use crate::tenant::currencies::model::Currency;
use crate::tenant::currencies::repository as currencies_repository;
use crate::tenant::services::model::ServiceFull;
use crate::tenant::services::repository as services_repository;
use crate::tenant::tasks::dto::user_input::TaskUserInput;
use crate::tenant::tasks::model::{Task, TaskFull};
use crate::tenant::tasks::types::task::{TaskFilterBy, TaskOrderBy};
use crate::tenant::taxes::model::TaxFull;
use crate::tenant::taxes::repository as taxes_repository;
use crate::tenant::users::model::User;
use crate::tenant::users::repository as users_repository;
use crate::tenant::worksheets::model::WorksheetFull;
use crate::tenant::worksheets::repository as worksheets_repository;
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use tracing::debug;
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait TasksRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> RepositoryResult<Task>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<TaskFull>;
    async fn get_full_by_worksheet_id(&self, worksheet_id: Uuid)
    -> RepositoryResult<Vec<TaskFull>>;
    async fn get_paged(
        &self,
        worksheet_id: Option<Uuid>,
        query_params: &ResourceQuery<TaskOrderBy, TaskFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<TaskFull>)>;
    async fn insert(&self, task_user_input: &TaskUserInput, sub: Uuid) -> RepositoryResult<Task>;
    async fn update(&self, task_user_input: &TaskUserInput) -> RepositoryResult<Task>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl TasksRepository for PgPool {
    async fn get(&self, id: Uuid) -> RepositoryResult<Task> {
        let mut conn = self.acquire().await?;
        get(&mut conn, id).await
    }
    async fn get_full(&self, id: Uuid) -> RepositoryResult<TaskFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut conn, id).await
    }
    async fn get_full_by_worksheet_id(
        &self,
        worksheet_id: Uuid,
    ) -> RepositoryResult<Vec<TaskFull>> {
        let mut conn = self.acquire().await?;
        get_full_by_worksheet_id(&mut conn, worksheet_id).await
    }
    async fn get_paged(
        &self,
        worksheet_id: Option<Uuid>,
        query_params: &ResourceQuery<TaskOrderBy, TaskFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<TaskFull>)> {
        let mut conn = self.acquire().await?;
        let total: i64 = total(&mut conn, worksheet_id, query_params.filtering()).await?;
        let order_by_clause = order_by_clause(query_params.ordering());
        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;
        let offset = i32::try_from(query_params.paging().offset().unwrap_or(0))?;

        debug!("worksheet_id before call: {:?}", worksheet_id);
        let tasks = match (
            worksheet_id,
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(worksheet_id), Some(filter_by), Some(value_unchecked)) => {
                let filter_by = match filter_by {
                    "name" => "services.name",
                    _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
                };
                let sql = format!(
                    r#"
                    SELECT
                        tasks.id,
                        tasks.worksheet_id,
                        tasks.service_id,
                        tasks.currency_code,
                        tasks.quantity,
                        tasks.price,
                        tasks.tax_id,
                        tasks.created_by_id,
                        tasks.status,
                        tasks.priority,
                        tasks.due_date,
                        tasks.created_at,
                        tasks.updated_at,
                        tasks.deleted_at,
                        tasks.description
                    FROM tasks
                    LEFT JOIN services ON tasks.service_id = services.id
                    WHERE tasks.deleted_at IS NULL
                        AND tasks.worksheet_id = $1
                        AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $2 || '%')
                    {order_by_clause}
                    LIMIT $3
                    OFFSET $4
                    "#
                );

                sqlx::query_as::<_, Task>(AssertSqlSafe(sql))
                    .bind(worksheet_id)
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(offset)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (None, Some(filter_by), Some(value_unchecked)) => {
                let filter_by = match filter_by {
                    "name" => "services.name",
                    _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
                };
                let sql = format!(
                    r#"
                    SELECT
                        tasks.id,
                        tasks.worksheet_id,
                        tasks.service_id,
                        tasks.currency_code,
                        tasks.quantity,
                        tasks.price,
                        tasks.tax_id,
                        tasks.created_by_id,
                        tasks.status,
                        tasks.priority,
                        tasks.due_date,
                        tasks.created_at,
                        tasks.updated_at,
                        tasks.deleted_at,
                        tasks.description
                    FROM tasks
                    LEFT JOIN services ON tasks.service_id = services.id
                    WHERE tasks.deleted_at IS NULL
                        AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $1 || '%')
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, Task>(AssertSqlSafe(sql))
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(offset)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (Some(worksheet_id), None, None) => {
                let sql = format!(
                    r#"
                    SELECT *
                    FROM tasks
                    WHERE tasks.deleted_at IS NULL
                        AND tasks.worksheet_id = $1
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, Task>(AssertSqlSafe(sql))
                    .bind(worksheet_id)
                    .bind(limit)
                    .bind(offset)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (_, _, _) => {
                let sql = format!(
                    r#"
                    SELECT *
                    FROM tasks
                    WHERE tasks.deleted_at IS NULL
                    {order_by_clause}
                    LIMIT $1
                    OFFSET $2
                    "#
                );

                sqlx::query_as::<_, Task>(AssertSqlSafe(sql))
                    .bind(limit)
                    .bind(offset)
                    .fetch_all(&mut *conn)
                    .await?
            }
        };

        Ok((
            PaginatorMeta {
                page: query_params.paging().page().unwrap_or(1).try_into()?,
                limit,
                total,
            },
            load_related_vec(&mut conn, tasks).await?,
        ))
    }
    async fn insert(&self, task_user_input: &TaskUserInput, sub: Uuid) -> RepositoryResult<Task> {
        Ok(sqlx::query_as::<_, Task>(
            "
            INSERT INTO tasks
                (
                    worksheet_id,
                    service_id,
                    currency_code,
                    quantity,
                    price,
                    tax_id,
                    created_by_id,
                    status,
                    priority,
                    due_date,
                    description
                )
            VALUES
                (
                     $1,
                     $2,
                     $3,
                     $4,
                     $5,
                     $6,
                     $7,
                     $8,
                     $9,
                     $10,
                     $11
                ) RETURNING *",
        )
        .bind(task_user_input.worksheet_id.as_uuid()?)
        .bind(task_user_input.service_id.as_uuid()?)
        .bind(task_user_input.currency_code.as_str()?)
        .bind(task_user_input.quantity.as_f64())
        .bind(task_user_input.price.as_f64())
        .bind(task_user_input.tax_id.as_uuid()?)
        .bind(sub)
        .bind(task_user_input.status.as_str()?)
        .bind(task_user_input.priority.as_str())
        .bind(task_user_input.due_date.as_date_naive())
        .bind(task_user_input.description.as_str())
        .fetch_one(self)
        .await?)
    }

    async fn update(&self, task_user_input: &TaskUserInput) -> RepositoryResult<Task> {
        let id = task_user_input
            .id
            .as_uuid()
            .ok_or_else(|| RepositoryError::InvalidInput("id".to_string()))?;
        Ok(sqlx::query_as::<_, Task>(
            r#"
            UPDATE tasks
            SET worksheet_id = $1,
                service_id = $2,
                currency_code = $3,
                quantity = $4,
                price = $5,
                tax_id = $6,
                status = $7,
                priority = $8,
                due_date = $9,
                description = $10
            WHERE id = $11
                AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(task_user_input.worksheet_id.as_uuid()?)
        .bind(task_user_input.service_id.as_uuid()?)
        .bind(task_user_input.currency_code.as_str()?)
        .bind(task_user_input.quantity.as_f64())
        .bind(task_user_input.price.as_f64())
        .bind(task_user_input.tax_id.as_uuid()?)
        .bind(task_user_input.status.as_str()?)
        .bind(task_user_input.priority.as_str())
        .bind(task_user_input.due_date.as_date_naive())
        .bind(task_user_input.description.as_str())
        .bind(id)
        .fetch_one(self)
        .await?)
    }

    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        sqlx::query(
            r#"
            UPDATE tasks
            SET deleted_at = NOW()
            WHERE id = $1
                AND deleted_at IS NULL
            "#,
        )
        .bind(id)
        .execute(self)
        .await?;

        Ok(())
    }
}

pub async fn get(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<Task> {
    Ok(sqlx::query_as::<_, Task>(
        r#"
            SELECT *
            FROM tasks
            WHERE tasks.deleted_at IS NULL
                AND tasks.id = $1
            "#,
    )
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn get_by_worksheet_id(
    conn: &mut sqlx::PgConnection,
    worksheet_id: Uuid,
) -> RepositoryResult<Vec<Task>> {
    Ok(sqlx::query_as::<_, Task>(
        r#"
            SELECT *
            FROM tasks
            WHERE tasks.deleted_at IS NULL
                AND tasks.status != 'closed'
                AND tasks.worksheet_id = $1
            "#,
    )
    .bind(worksheet_id)
    .fetch_all(conn)
    .await?)
}

pub async fn total(
    conn: &mut sqlx::PgConnection,
    worksheet_id: Option<Uuid>,
    filter: &Filtering<TaskFilterBy>,
) -> RepositoryResult<i64> {
    let total = match (
        worksheet_id,
        filter.filter_by(),       // Security: ValueObject
        filter.value_unchecked(), // Security: bind
    ) {
        (Some(worksheet_id), Some(filter_by), Some(value_unchecked)) => {
            let filter_by = match filter_by {
                "name" => "services.name",
                _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
            };
            sqlx::query_scalar(AssertSqlSafe(format!(
                r#"SELECT COUNT(*) FROM tasks
                        LEFT JOIN services ON tasks.service_id = services.id
                        WHERE tasks.deleted_at IS NULL
                            AND tasks.worksheet_id = $1
                            AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $2 || '%')"#
            )))
            .bind(worksheet_id)
            .bind(value_unchecked)
            .fetch_one(&mut *conn)
            .await?
        }
        (None, Some(filter_by), Some(value_unchecked)) => {
            let filter_by = match filter_by {
                "name" => "services.name",
                _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
            };
            sqlx::query_scalar(AssertSqlSafe(format!(
                r#"SELECT COUNT(*) FROM tasks
                        LEFT JOIN services ON tasks.service_id = services.id
                        WHERE tasks.deleted_at IS NULL
                            AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $1 || '%')"#
            )))
            .bind(value_unchecked)
            .fetch_one(&mut *conn)
            .await?
        }
        (Some(worksheet_id), None, None) => {
            sqlx::query_scalar(
                r#"SELECT COUNT(*) FROM tasks
                        LEFT JOIN services ON tasks.service_id = services.id
                        WHERE tasks.deleted_at IS NULL
                            AND tasks.worksheet_id = $1
                "#,
            )
            .bind(worksheet_id)
            .fetch_one(&mut *conn)
            .await?
        }
        (_, _, _) => {
            sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE deleted_at IS NULL")
                .fetch_one(&mut *conn)
                .await?
        }
    };

    Ok(total)
}

pub fn order_by_clause(ordering: &Ordering<TaskOrderBy>) -> String {
    match (
        ordering.order_by(), // Security: ValueObject
        ordering.order(),    // Security: enum
    ) {
        (Some(order_by), Some(order)) => format!("ORDER BY tasks.{order_by} {order}"),
        (_, _) => "ORDER BY tasks.updated_at DESC".to_string(),
    }
}

pub async fn get_full(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<TaskFull> {
    let task = get(&mut *conn, id).await?;
    load_related(conn, task).await
}

pub async fn get_full_by_worksheet_id(
    conn: &mut sqlx::PgConnection,
    worksheet_id: Uuid,
) -> RepositoryResult<Vec<TaskFull>> {
    let task = get_by_worksheet_id(&mut *conn, worksheet_id).await?;
    load_related_vec(conn, task).await
}

async fn load_related(conn: &mut sqlx::PgConnection, task: Task) -> RepositoryResult<TaskFull> {
    let worksheet = worksheets_repository::get_full_archive(&mut *conn, task.worksheet_id).await?;
    let service = services_repository::get_full_archive(&mut *conn, task.service_id).await?;
    let currency = currencies_repository::get(&mut *conn, &task.currency_code).await?;
    let tax = taxes_repository::get_full_archive(&mut *conn, task.tax_id).await?;
    let created_by = users_repository::get_archive(&mut *conn, task.created_by_id).await?;

    Ok(TaskFull::from((
        task, worksheet, service, currency, tax, created_by,
    )))
}

async fn load_related_vec(
    conn: &mut sqlx::PgConnection,
    tasks: Vec<Task>,
) -> RepositoryResult<Vec<TaskFull>> {
    let worksheet_map = worksheets_repository::get_full_vec_archive(
        &mut *conn,
        &tasks.iter().map(|v| v.worksheet_id).collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, WorksheetFull>>();
    let service_map = services_repository::get_full_vec_archive(
        &mut *conn,
        &tasks.iter().map(|v| v.service_id).collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, ServiceFull>>();
    let currency_map = currencies_repository::get_vec(
        &mut *conn,
        &tasks
            .iter()
            .map(|v| v.currency_code.as_str())
            .collect::<Vec<&str>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.code.clone(), v))
    .collect::<HashMap<String, Currency>>();
    let tax_map = taxes_repository::get_full_vec_archive(
        &mut *conn,
        &tasks.iter().map(|v| v.tax_id).collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, TaxFull>>();
    let created_by_map = users_repository::get_vec_archive(
        &mut *conn,
        &tasks.iter().map(|v| v.created_by_id).collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut tasks_full_vec = vec![];

    for task in tasks {
        let worksheet = worksheet_map
            .get(&task.worksheet_id)
            .ok_or(RepositoryError::UnexpectedMissingData("worksheet"))?
            .clone();
        let service = service_map
            .get(&task.service_id)
            .ok_or(RepositoryError::UnexpectedMissingData("service"))?
            .clone();
        let currency = currency_map
            .get(&task.currency_code)
            .ok_or(RepositoryError::UnexpectedMissingData("currency"))?
            .clone();
        let tax = tax_map
            .get(&task.tax_id)
            .ok_or(RepositoryError::UnexpectedMissingData("tax"))?
            .clone();
        let created_by = created_by_map
            .get(&task.created_by_id)
            .ok_or(RepositoryError::UnexpectedMissingData("created_by"))?
            .clone();

        tasks_full_vec.push(TaskFull::from((
            task, worksheet, service, currency, tax, created_by,
        )))
    }

    Ok(tasks_full_vec)
}
