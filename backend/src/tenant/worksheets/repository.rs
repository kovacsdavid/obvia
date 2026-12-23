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
use crate::common::model::SelectOption;
use crate::common::query_parser::ResourceQuery;
use crate::tenant::customers::model::CustomerFull;
use crate::tenant::customers::repository as customers_repository;
use crate::tenant::users::model::User;
use crate::tenant::users::repository as users_repository;
use crate::tenant::worksheets::dto::user_input::WorksheetUserInput;
use crate::tenant::worksheets::model::{Worksheet, WorksheetFull};
use crate::tenant::worksheets::types::worksheet::{WorksheetFilterBy, WorksheetOrderBy};
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use std::collections::HashMap;
use uuid::Uuid;

// CTE to calculate material_costs and work_costs
static MC_WC_CTE: &str = r#"
    WITH material_costs AS (
        SELECT reference_id as worksheet_id,
            sum(
                abs(inventory_movements.quantity) * COALESCE(inventory_movements.unit_price, 0)
            ) as net_material_cost,
            sum(
                (abs(inventory_movements.quantity) * COALESCE(inventory_movements.unit_price, 0)
            ) * (
                    CASE WHEN taxes.is_rate_applicable THEN ((taxes.rate / 100) + 1)
                    ELSE 1
                    END
                )
            ) as gross_material_cost
        FROM inventory_movements
        LEFT JOIN taxes ON inventory_movements.tax_id = taxes.id
        WHERE reference_type = 'worksheets'
            AND movement_type = 'out'
        GROUP BY reference_id
    ),
    work_costs AS (
        SELECT worksheet_id,
               sum(abs(COALESCE(quantity, 0)) * COALESCE(price, 0)) as net_work_cost,
               sum(
                    abs(COALESCE(quantity, 0))
                    * COALESCE(price, 0)
                    * (
                          CASE WHEN taxes.is_rate_applicable
                          THEN ((taxes.rate / 100) + 1)
                          ELSE 1
                          END
                    )
                ) as gross_work_cost
        FROM tasks
        LEFT JOIN taxes ON tasks.tax_id = taxes.id
        WHERE tasks.deleted_at IS NULL
        GROUP BY worksheet_id
    )
"#;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait WorksheetsRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> RepositoryResult<Worksheet>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<WorksheetFull>;
    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<WorksheetOrderBy, WorksheetFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<WorksheetFull>)>;
    async fn insert(
        &self,
        worksheet_user_input: &WorksheetUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Worksheet>;
    async fn update(
        &self,
        worksheet_user_input: &WorksheetUserInput,
    ) -> RepositoryResult<Worksheet>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl WorksheetsRepository for PgPool {
    async fn get(&self, id: Uuid) -> RepositoryResult<Worksheet> {
        let mut conn = self.acquire().await?;
        get(&mut conn, id).await
    }

    async fn get_full(&self, id: Uuid) -> RepositoryResult<WorksheetFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut conn, id).await
    }
    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            r#"
                SELECT worksheets.id::VARCHAR as value,
                       worksheets.display_id as title
                FROM worksheets
                WHERE deleted_at IS NULL
                ORDER BY display_id
            "#,
        )
        .fetch_all(self)
        .await?)
    }
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<WorksheetOrderBy, WorksheetFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<WorksheetFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM worksheets
                    WHERE deleted_at IS NULL
                        AND ($1::TEXT IS NULL OR worksheets.{filter_by}::TEXT ILIKE '%' || $1 || '%')"#
                )))
                .bind(value_unchecked)
                .fetch_one(&mut *conn)
                .await?
            }
            (_, _) => {
                sqlx::query_as("SELECT COUNT(*) FROM worksheets WHERE deleted_at IS NULL")
                    .fetch_one(&mut *conn)
                    .await?
            }
        };

        let order_by_clause = match (
            query_params.ordering().order_by(), // Security: ValueObject
            query_params.ordering().order(),    // Security: enum
        ) {
            (Some(order_by), Some(order)) => format!("ORDER BY worksheets.{order_by} {order}"),
            (_, _) => "ORDER BY worksheets.updated_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let worksheet_vec = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let sql = format!(
                    r#"
                        {MC_WC_CTE}
                        SELECT *,
                        COALESCE(mc.net_material_cost, 0)          as net_material_cost,
                        COALESCE(mc.gross_material_cost, 0)        as gross_material_cost,
                        COALESCE(wc.net_work_cost, 0)              as net_work_cost,
                        COALESCE(wc.gross_work_cost, 0)            as gross_work_cost
                        FROM worksheets
                        LEFT JOIN material_costs mc ON mc.worksheet_id = worksheets.id
                        LEFT JOIN work_costs wc ON wc.worksheet_id = worksheets.id
                        WHERE worksheets.deleted_at IS NULL
                            AND ($1::TEXT IS NULL OR worksheets.{filter_by}::TEXT ILIKE '%' || $1 || '%')
                        {order_by_clause}
                        LIMIT $2
                        OFFSET $3
                    "#
                );

                sqlx::query_as::<_, Worksheet>(AssertSqlSafe(sql))
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (_, _) => {
                let sql = format!(
                    r#"
                        {MC_WC_CTE}
                        SELECT *,
                               COALESCE(mc.net_material_cost, 0)          as net_material_cost,
                               COALESCE(mc.gross_material_cost, 0)        as gross_material_cost,
                               COALESCE(wc.net_work_cost, 0)              as net_work_cost,
                               COALESCE(wc.gross_work_cost, 0)            as gross_work_cost
                        FROM worksheets
                        LEFT JOIN material_costs mc ON mc.worksheet_id = worksheets.id
                        LEFT JOIN work_costs wc ON wc.worksheet_id = worksheets.id
                        WHERE worksheets.deleted_at IS NULL
                        {order_by_clause}
                        LIMIT $1
                        OFFSET $2
                    "#
                );

                sqlx::query_as::<_, Worksheet>(AssertSqlSafe(sql))
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
        };

        Ok((
            PaginatorMeta {
                page: query_params.paging().page().unwrap_or(1).try_into()?,
                limit,
                total: total.0,
            },
            load_related_vec(&mut conn, worksheet_vec).await?,
        ))
    }

    async fn insert(
        &self,
        worksheet_user_input: &WorksheetUserInput,
        sub: Uuid,
    ) -> Result<Worksheet, RepositoryError> {
        let mut conn = self.acquire().await?;
        let prefix: Option<String> = sqlx::query_scalar(
            "SELECT document_prefix FROM owner_profile
                WHERE document_prefix ~ '^[A-Z0-9]{1,10}$'
                LIMIT 1",
        )
        .fetch_optional(&mut *conn)
        .await?;

        let prefix = prefix.ok_or(RepositoryError::DocumentPrefixNotSet)?;

        let new_worksheet_id: Uuid = sqlx::query_scalar(
            "WITH counter AS (
                 INSERT INTO document_counters (document_type, year, last_value)
                 VALUES ('worksheet', EXTRACT(YEAR FROM now())::int, 1)
                 ON CONFLICT (document_type, year)
                 DO UPDATE SET last_value = document_counters.last_value + 1
                 RETURNING year, last_value
             )
             INSERT INTO worksheets
                 (display_id, display_year, display_seq, description, customer_id,
                  created_by_id, status)
             SELECT $1 || '-ML-' || counter.year || '-' || counter.last_value,
                    counter.year,
                    counter.last_value,
                    $2, $3, $4, $5
             FROM counter
             RETURNING id",
        )
        .bind(prefix)
        .bind(worksheet_user_input.description.as_str())
        .bind(worksheet_user_input.customer_id.as_uuid()?)
        .bind(sub)
        .bind(worksheet_user_input.status.as_str()?)
        .fetch_one(&mut *conn)
        .await?;

        get(&mut conn, new_worksheet_id).await
    }

    async fn update(
        &self,
        worksheet_user_input: &WorksheetUserInput,
    ) -> RepositoryResult<Worksheet> {
        let mut conn = self.acquire().await?;
        let id = worksheet_user_input
            .id
            .as_uuid()
            .ok_or_else(|| RepositoryError::InvalidInput("id".to_string()))?;
        sqlx::query(
            r#"
                UPDATE worksheets
                SET description = $1,
                    customer_id = $2,
                    status = $3
                WHERE id = $4
                    AND deleted_at IS NULL
            "#,
        )
        .bind(worksheet_user_input.description.as_str())
        .bind(worksheet_user_input.customer_id.as_uuid()?)
        .bind(worksheet_user_input.status.as_str()?)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        get(&mut conn, id).await
    }

    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        sqlx::query(
            r#"
                UPDATE worksheets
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

pub async fn get(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<Worksheet> {
    Ok(sqlx::query_as::<_, Worksheet>(AssertSqlSafe(format!(
        r#"
            {MC_WC_CTE}
            SELECT *,
            COALESCE(mc.net_material_cost, 0)          as net_material_cost,
            COALESCE(mc.gross_material_cost, 0)        as gross_material_cost,
            COALESCE(wc.net_work_cost, 0)              as net_work_cost,
            COALESCE(wc.gross_work_cost, 0)            as gross_work_cost
            FROM worksheets
            LEFT JOIN material_costs mc ON mc.worksheet_id = worksheets.id
            LEFT JOIN work_costs wc ON wc.worksheet_id = worksheets.id
            WHERE worksheets.deleted_at IS NULL
                AND worksheets.id = $1
        "#
    )))
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn get_archive(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<Worksheet> {
    Ok(sqlx::query_as::<_, Worksheet>(AssertSqlSafe(format!(
        r#"
            {MC_WC_CTE}
            SELECT *,
            COALESCE(mc.net_material_cost, 0)          as net_material_cost,
            COALESCE(mc.gross_material_cost, 0)        as gross_material_cost,
            COALESCE(wc.net_work_cost, 0)              as net_work_cost,
            COALESCE(wc.gross_work_cost, 0)            as gross_work_cost
            FROM worksheets
            LEFT JOIN material_costs mc ON mc.worksheet_id = worksheets.id
            LEFT JOIN work_costs wc ON wc.worksheet_id = worksheets.id
            WHERE worksheets.id = $1
        "#
    )))
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn get_vec(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<Worksheet>> {
    Ok(sqlx::query_as::<_, Worksheet>(AssertSqlSafe(format!(
        r#"
            {MC_WC_CTE}
            SELECT *,
            COALESCE(mc.net_material_cost, 0)          as net_material_cost,
            COALESCE(mc.gross_material_cost, 0)        as gross_material_cost,
            COALESCE(wc.net_work_cost, 0)              as net_work_cost,
            COALESCE(wc.gross_work_cost, 0)            as gross_work_cost
            FROM worksheets
            LEFT JOIN material_costs mc ON mc.worksheet_id = worksheets.id
            LEFT JOIN work_costs wc ON wc.worksheet_id = worksheets.id
            WHERE worksheets.deleted_at IS NULL
                AND worksheets.id = ANY($1)
        "#,
    )))
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

pub async fn get_vec_archive(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<Worksheet>> {
    Ok(sqlx::query_as::<_, Worksheet>(AssertSqlSafe(format!(
        r#"
            {MC_WC_CTE}
            SELECT *,
            COALESCE(mc.net_material_cost, 0)          as net_material_cost,
            COALESCE(mc.gross_material_cost, 0)        as gross_material_cost,
            COALESCE(wc.net_work_cost, 0)              as net_work_cost,
            COALESCE(wc.gross_work_cost, 0)            as gross_work_cost
            FROM worksheets
            LEFT JOIN material_costs mc ON mc.worksheet_id = worksheets.id
            LEFT JOIN work_costs wc ON wc.worksheet_id = worksheets.id
            WHERE worksheets.id = ANY($1)
        "#,
    )))
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

pub async fn get_full(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<WorksheetFull> {
    let worksheet = get(&mut *conn, id).await?;
    load_related(conn, worksheet).await
}

pub async fn get_full_archive(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<WorksheetFull> {
    let worksheet = get_archive(&mut *conn, id).await?;
    load_related(conn, worksheet).await
}

pub async fn get_full_vec_archive(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<WorksheetFull>> {
    let worksheet_vec = get_vec_archive(&mut *conn, ids).await?;
    load_related_vec(conn, worksheet_vec).await
}

async fn load_related(
    conn: &mut sqlx::PgConnection,
    worksheet: Worksheet,
) -> RepositoryResult<WorksheetFull> {
    let customer =
        customers_repository::get_full_archive(&mut *conn, worksheet.customer_id, false).await?;
    let created_by = users_repository::get_archive(&mut *conn, worksheet.created_by_id).await?;

    Ok(WorksheetFull::from((worksheet, customer, created_by)))
}

async fn load_related_vec(
    conn: &mut sqlx::PgConnection,
    worksheets: Vec<Worksheet>,
) -> RepositoryResult<Vec<WorksheetFull>> {
    let customer_map = customers_repository::get_full_vec_archive(
        &mut *conn,
        &worksheets
            .iter()
            .map(|v| v.customer_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, CustomerFull>>();
    let created_by_map = users_repository::get_vec_archive(
        &mut *conn,
        &worksheets
            .iter()
            .map(|v| v.created_by_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut worksheet_full_vec = vec![];

    for worksheet in worksheets {
        let customer = customer_map
            .get(&worksheet.customer_id)
            .ok_or(RepositoryError::UnexpectedMissingData("customer"))?
            .clone();
        let created_by = created_by_map
            .get(&worksheet.created_by_id)
            .ok_or(RepositoryError::UnexpectedMissingData("created_by"))?
            .clone();

        worksheet_full_vec.push(WorksheetFull::from((worksheet, customer, created_by)));
    }

    Ok(worksheet_full_vec)
}
