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

use crate::common::dto::PaginatorMeta;
use crate::common::error::{RepositoryError, RepositoryResult};
use crate::common::query_parser::ResourceQuery;
use crate::tenant::tasks::dto::user_input::TaskUserInput;
use crate::tenant::tasks::model::{Task, TaskResolved};
use crate::tenant::tasks::types::task::{TaskFilterBy, TaskOrderBy};
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait TasksRepository: Send + Sync {
    async fn get_by_id(&self, id: Uuid) -> RepositoryResult<Task>;
    async fn get_resolved_by_id(&self, id: Uuid) -> RepositoryResult<TaskResolved>;
    async fn get_resolved_by_worksheet_id(
        &self,
        worksheet_id: Uuid,
    ) -> RepositoryResult<Vec<TaskResolved>>;
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<TaskOrderBy, TaskFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<TaskResolved>)>;
    async fn insert(&self, task_user_input: &TaskUserInput, sub: Uuid) -> RepositoryResult<Task>;
    async fn update(&self, task_user_input: &TaskUserInput) -> RepositoryResult<Task>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl TasksRepository for PgPool {
    async fn get_by_id(&self, id: Uuid) -> RepositoryResult<Task> {
        Ok(sqlx::query_as::<_, Task>(
            r#"
            SELECT *
            FROM tasks
            WHERE tasks.deleted_at IS NULL
                AND tasks.id = $1
            "#,
        )
        .bind(id)
        .fetch_one(self)
        .await?)
    }
    async fn get_resolved_by_id(&self, id: Uuid) -> RepositoryResult<TaskResolved> {
        Ok(sqlx::query_as::<_, TaskResolved>(
            r#"
            SELECT
                tasks.id as id,
                tasks.worksheet_id as worksheet_id,
                worksheets.display_id as worksheet,
                tasks.service_id as service_id,
                services.name as service,
                tasks.currency_code as currency_code,
                tasks.quantity as quantity,
                tasks.price as price,
                tasks.tax_id as tax_id,
                taxes.description as tax,
                tasks.created_by_id as created_by_id,
                users.last_name || ' ' || users.first_name as created_by,
                tasks.status as status,
                tasks.priority as priority,
                tasks.due_date as due_date,
                tasks.created_at as created_at,
                tasks.updated_at as updated_at,
                tasks.deleted_at as deleted_at,
                tasks.description as description
            FROM tasks
            LEFT JOIN worksheets ON tasks.worksheet_id = worksheets.id
            LEFT JOIN services ON tasks.service_id = services.id
            LEFT JOIN taxes ON tasks.tax_id = taxes.id
            LEFT JOIN users ON tasks.created_by_id = users.id
            WHERE tasks.deleted_at IS NULL
                AND tasks.id = $1
            "#,
        )
        .bind(id)
        .fetch_one(self)
        .await?)
    }
    async fn get_resolved_by_worksheet_id(
        &self,
        worksheet_id: Uuid,
    ) -> RepositoryResult<Vec<TaskResolved>> {
        Ok(sqlx::query_as::<_, TaskResolved>(
            r#"
            SELECT
                tasks.id as id,
                tasks.worksheet_id as worksheet_id,
                worksheets.display_id as worksheet,
                tasks.service_id as service_id,
                services.name as service,
                tasks.currency_code as currency_code,
                tasks.quantity as quantity,
                tasks.price as price,
                tasks.tax_id as tax_id,
                taxes.description as tax,
                tasks.created_by_id as created_by_id,
                users.last_name || ' ' || users.first_name as created_by,
                tasks.status as status,
                tasks.priority as priority,
                tasks.due_date as due_date,
                tasks.created_at as created_at,
                tasks.updated_at as updated_at,
                tasks.deleted_at as deleted_at,
                tasks.description as description
            FROM tasks
            LEFT JOIN worksheets ON tasks.worksheet_id = worksheets.id
            LEFT JOIN services ON tasks.service_id = services.id
            LEFT JOIN taxes ON tasks.tax_id = taxes.id
            LEFT JOIN users ON tasks.created_by_id = users.id
            WHERE tasks.deleted_at IS NULL
                AND tasks.status != 'closed'
                AND worksheets.id = $1
            "#,
        )
        .bind(worksheet_id)
        .fetch_all(self)
        .await?)
    }
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<TaskOrderBy, TaskFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<TaskResolved>)> {
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let filter_by = match filter_by {
                    "name" => "services.name",
                    _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
                };
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM tasks
                        LEFT JOIN services ON tasks.service_id = services.id
                        WHERE tasks.deleted_at IS NULL
                            AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $1 || '%')"#
                )))
                .bind(value_unchecked)
                .fetch_one(self)
                .await?
            }
            (_, _) => {
                sqlx::query_as("SELECT COUNT(*) FROM tasks WHERE deleted_at IS NULL")
                    .fetch_one(self)
                    .await?
            }
        };

        let order_by_clause = match (
            query_params.ordering().order_by(), // Security: ValueObject
            query_params.ordering().order(),    // Security: enum
        ) {
            (Some(order_by), Some(order)) => format!("ORDER BY tasks.{order_by} {order}"),
            (_, _) => "ORDER BY tasks.updated_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let tasks = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let filter_by = match filter_by {
                    "name" => "services.name",
                    _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
                };
                let sql = format!(
                    r#"
                    SELECT
                        tasks.id as id,
                        tasks.worksheet_id as worksheet_id,
                        worksheets.display_id as worksheet,
                        tasks.service_id as service_id,
                        services.name as service,
                        tasks.currency_code as currency_code,
                        tasks.quantity as quantity,
                        tasks.price as price,
                        tasks.tax_id as tax_id,
                        taxes.description as tax,
                        tasks.created_by_id as created_by_id,
                        users.last_name || ' ' || users.first_name as created_by,
                        tasks.status as status,
                        tasks.priority as priority,
                        tasks.due_date as due_date,
                        tasks.created_at as created_at,
                        tasks.updated_at as updated_at,
                        tasks.deleted_at as deleted_at,
                        tasks.description as description
                    FROM tasks
                    LEFT JOIN worksheets ON tasks.worksheet_id = worksheets.id
                    LEFT JOIN services ON tasks.service_id = services.id
                    LEFT JOIN taxes ON tasks.tax_id = taxes.id
                    LEFT JOIN users ON tasks.created_by_id = users.id
                    WHERE tasks.deleted_at IS NULL
                        AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $1 || '%')
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, TaskResolved>(AssertSqlSafe(sql))
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(self)
                    .await?
            }
            (_, _) => {
                let sql = format!(
                    r#"
                    SELECT
                        tasks.id as id,
                        tasks.worksheet_id as worksheet_id,
                        worksheets.display_id as worksheet,
                        tasks.service_id as service_id,
                        services.name as service,
                        tasks.currency_code as currency_code,
                        tasks.quantity as quantity,
                        tasks.price as price,
                        tasks.tax_id as tax_id,
                        taxes.description as tax,
                        tasks.created_by_id as created_by_id,
                        users.last_name || ' ' || users.first_name as created_by,
                        tasks.status as status,
                        tasks.priority as priority,
                        tasks.due_date as due_date,
                        tasks.created_at as created_at,
                        tasks.updated_at as updated_at,
                        tasks.deleted_at as deleted_at,
                        tasks.description as description
                    FROM tasks
                    LEFT JOIN worksheets ON tasks.worksheet_id = worksheets.id
                    LEFT JOIN services ON tasks.service_id = services.id
                    LEFT JOIN taxes ON tasks.tax_id = taxes.id
                    LEFT JOIN users ON tasks.created_by_id = users.id
                    WHERE tasks.deleted_at IS NULL
                    {order_by_clause}
                    LIMIT $1
                    OFFSET $2
                    "#
                );

                sqlx::query_as::<_, TaskResolved>(AssertSqlSafe(sql))
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(self)
                    .await?
            }
        };

        Ok((
            PaginatorMeta {
                page: query_params.paging().page().unwrap_or(1).try_into()?,
                limit,
                total: total.0,
            },
            tasks,
        ))
    }
    async fn insert(&self, task_user_input: &TaskUserInput, sub: Uuid) -> RepositoryResult<Task> {
        Ok(sqlx::query_as::<_, Task>(
            "INSERT INTO tasks (worksheet_id, service_id, currency_code, quantity, price, tax_id, created_by_id, status, priority, due_date, description)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING *"
        )
            .bind(task_user_input.worksheet_id.as_uuid()?)
            .bind(task_user_input.service_id.as_uuid()?)
            .bind(task_user_input.currency_code.as_str()?)
            .bind(task_user_input.quantity.as_f64())
            .bind(task_user_input.price.as_f64())
            .bind(task_user_input.tax_id.as_uuid()?)
            .bind(sub)
            .bind(task_user_input.status.as_str()? )
            .bind(task_user_input.priority.as_str())
            .bind(task_user_input.due_date.as_date_naive())
            .bind(task_user_input.description.as_str())
            .fetch_one(self)
            .await?
        )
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
