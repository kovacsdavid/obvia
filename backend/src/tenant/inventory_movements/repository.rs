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
use crate::common::query_parser::ResourceQuery;
use crate::tenant::inventory::{model::InventoryFull, repository as inventory_repository};
use crate::tenant::inventory_movements::dto::user_input::InventoryMovementUserInput;
use crate::tenant::inventory_movements::model::{InventoryMovement, InventoryMovementFull};
use crate::tenant::inventory_movements::types::{
    InventoryMovementFilterBy, InventoryMovementOrderBy,
};
use crate::tenant::taxes::{model::TaxFull, repository as taxes_repository};
use crate::tenant::users::{model::User, repository as users_repository};
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait InventoryMovementsRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> RepositoryResult<InventoryMovement>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<InventoryMovementFull>;
    async fn get_full_vec_by_worksheet_id(
        &self,
        worksheet_id: Uuid,
    ) -> RepositoryResult<Vec<InventoryMovementFull>>;
    async fn get_paged_by_inventory_id(
        &self,
        query_params: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        inventory_id: Uuid,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryMovementFull>)>;

    async fn get_paged_by_worksheet_id(
        &self,
        query_params: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        worksheet_id: Uuid,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryMovementFull>)>;
    async fn insert(
        &self,
        inventory_movement_user_input: &InventoryMovementUserInput,
        sub: Uuid,
    ) -> RepositoryResult<InventoryMovement>;
    async fn update(
        &self,
        inventory_movement_user_input: &InventoryMovementUserInput,
    ) -> RepositoryResult<InventoryMovement>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl InventoryMovementsRepository for PgPool {
    async fn get(&self, id: Uuid) -> RepositoryResult<InventoryMovement> {
        let mut conn = self.acquire().await?;
        get(&mut conn, id).await
    }

    async fn get_full(&self, id: Uuid) -> RepositoryResult<InventoryMovementFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut conn, id).await
    }
    async fn get_full_vec_by_worksheet_id(
        &self,
        worksheet_id: Uuid,
    ) -> RepositoryResult<Vec<InventoryMovementFull>> {
        let mut conn = self.acquire().await?;
        get_full_vec_by_worksheet_id(&mut conn, worksheet_id).await
    }
    async fn get_paged_by_inventory_id(
        &self,
        query_params: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        inventory_id: Uuid,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryMovementFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM inventory_movements
                        WHERE inventory_id = $1
                            AND ($2::TEXT IS NULL OR inventory_movements.{filter_by}::TEXT ILIKE '%' || $2 || '%')"#,
                )))
                    .bind(inventory_id)
                    .bind(value_unchecked)
                    .fetch_one(&mut *conn)
                    .await?
            },
            (_, _) => {
                sqlx::query_as(
                    r#"SELECT COUNT(*) FROM inventory_movements
                        WHERE inventory_id = $1"#,
                )
                    .bind(inventory_id)
                    .fetch_one(&mut *conn)
                    .await?
            }
        };

        let order_by_clause = match (
            query_params.ordering().order_by(), // Security: ValueObject
            query_params.ordering().order(),    // Security: enum
        ) {
            (Some(order_by), Some(order)) => {
                format!("ORDER BY inventory_movements.{order_by} {order}")
            }
            (_, _) => "ORDER BY inventory_movements.created_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let inventory_movement_vec = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let query = format!(
                    r#"
                    SELECT *
                    FROM inventory_movements
                    WHERE inventory_movements.inventory_id = $1
                        AND ($2::TEXT IS NULL OR inventory_movements.{filter_by}::TEXT ILIKE '%' || $2 || '%')
                    {order_by_clause}
                    LIMIT $3
                    OFFSET $4
                    "#
                );

                sqlx::query_as::<_, InventoryMovement>(AssertSqlSafe(query))
                    .bind(inventory_id)
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (_, _) => {
                let query = format!(
                    r#"
                    SELECT *
                    FROM inventory_movements
                    WHERE inventory_movements.inventory_id = $1
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, InventoryMovement>(AssertSqlSafe(query))
                    .bind(inventory_id)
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
            load_related_vec(&mut conn, inventory_movement_vec).await?,
        ))
    }
    async fn get_paged_by_worksheet_id(
        &self,
        query_params: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        worksheet_id: Uuid,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryMovementFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM inventory_movements
                        WHERE reference_id = $1
                            AND reference_type = 'worksheets'
                            AND ($2::TEXT IS NULL OR inventory_movements.{filter_by}::TEXT ILIKE '%' || $2 || '%')"#,
                )))
                    .bind(worksheet_id)
                    .bind(value_unchecked)
                    .fetch_one(&mut *conn)
                    .await?
            },
            (_, _) => {
                sqlx::query_as(
                    r#"SELECT COUNT(*) FROM inventory_movements
                        WHERE reference_id = $1
                            AND reference_type = 'worksheets'
                    "#,
                )
                    .bind(worksheet_id)
                    .fetch_one(&mut *conn)
                    .await?
            }
        };

        let order_by_clause = match (
            query_params.ordering().order_by(), // Security: ValueObject
            query_params.ordering().order(),    // Security: enum
        ) {
            (Some(order_by), Some(order)) => {
                format!("ORDER BY inventory_movements.{order_by} {order}")
            }
            (_, _) => "ORDER BY inventory_movements.created_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let inventory_movement_vec = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let query = format!(
                    r#"
                    SELECT *
                    FROM inventory_movements
                    WHERE inventory_movements.reference_id = $1
                        AND inventory_movements.reference_type = 'worksheets'
                        AND ($2::TEXT IS NULL OR inventory_movements.{filter_by}::TEXT ILIKE '%' || $2 || '%')
                    {order_by_clause}
                    LIMIT $3
                    OFFSET $4
                    "#
                );

                sqlx::query_as::<_, InventoryMovement>(AssertSqlSafe(query))
                    .bind(worksheet_id)
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (_, _) => {
                let query = format!(
                    r#"
                    SELECT *
                    FROM inventory_movements
                    WHERE inventory_movements.reference_id = $1
                        AND inventory_movements.reference_type = 'worksheets'
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, InventoryMovement>(AssertSqlSafe(query))
                    .bind(worksheet_id)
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
            load_related_vec(&mut conn, inventory_movement_vec).await?,
        ))
    }

    async fn insert(
        &self,
        inventory_movement_user_input: &InventoryMovementUserInput,
        sub: Uuid,
    ) -> RepositoryResult<InventoryMovement> {
        let reference_type = match &inventory_movement_user_input.reference_type {
            Some(v) => Some(v.as_str()?),
            None => None,
        };
        Ok(sqlx::query_as::<_, InventoryMovement>(
            r#"
            INSERT INTO inventory_movements (
                inventory_id, movement_type, quantity, reference_type, reference_id, unit_price,
                tax_id, created_by_id
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(inventory_movement_user_input.inventory_id.as_uuid()?)
        .bind(inventory_movement_user_input.movement_type.as_str()?)
        .bind(
            inventory_movement_user_input
                .quantity(inventory_movement_user_input.movement_type.as_str()? == "out")
                .map_err(|_| RepositoryError::InvalidInput("quantity".to_string()))?,
        )
        .bind(reference_type)
        .bind(inventory_movement_user_input.reference_id.as_uuid())
        .bind(inventory_movement_user_input.unit_price.as_f64())
        .bind(inventory_movement_user_input.tax_id.as_uuid()?)
        .bind(sub)
        .fetch_one(self)
        .await?)
    }

    async fn update(
        &self,
        _inventory_movement_user_input: &InventoryMovementUserInput,
    ) -> RepositoryResult<InventoryMovement> {
        // TODO: implement this function!
        todo!()
    }

    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        let _ = sqlx::query(
            r#"
                DELETE FROM inventory_movements WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self)
        .await?;
        Ok(())
    }
}

pub async fn get(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<InventoryMovement> {
    Ok(sqlx::query_as::<_, InventoryMovement>(
        r#"
            SELECT *
            FROM inventory_movements
            WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_one(conn)
    .await?)
}

async fn get_vec_by_worksheet_id(
    conn: &mut sqlx::PgConnection,
    worksheet_id: Uuid,
) -> RepositoryResult<Vec<InventoryMovement>> {
    Ok(sqlx::query_as::<_, InventoryMovement>(
        r#"
            SELECT *
            FROM inventory_movements
            WHERE inventory_movements.reference_id = $1
                AND inventory_movements.reference_type = 'worksheets'
                AND inventory_movements.movement_type = 'out'
        "#,
    )
    .bind(worksheet_id)
    .fetch_all(conn)
    .await?)
}

pub async fn get_full_vec_by_worksheet_id(
    conn: &mut sqlx::PgConnection,
    worksheet_id: Uuid,
) -> RepositoryResult<Vec<InventoryMovementFull>> {
    let inventory_movement = get_vec_by_worksheet_id(&mut *conn, worksheet_id).await?;
    load_related_vec(&mut *conn, inventory_movement).await
}

pub async fn get_full(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<InventoryMovementFull> {
    let inventory_movement = get(&mut *conn, id).await?;
    load_related(&mut *conn, inventory_movement).await
}

async fn load_related(
    conn: &mut sqlx::PgConnection,
    inventory_movement: InventoryMovement,
) -> RepositoryResult<InventoryMovementFull> {
    let inventory =
        inventory_repository::get_full_archive(&mut *conn, inventory_movement.inventory_id).await?;
    let tax = taxes_repository::get_full_archive(&mut *conn, inventory_movement.tax_id).await?;
    let created_by =
        users_repository::get_archive(&mut *conn, inventory_movement.created_by_id).await?;

    Ok(InventoryMovementFull::from((
        inventory_movement,
        inventory,
        tax,
        created_by,
    )))
}

async fn load_related_vec(
    conn: &mut sqlx::PgConnection,
    invenotry_movement_vec: Vec<InventoryMovement>,
) -> RepositoryResult<Vec<InventoryMovementFull>> {
    let inventory_map = inventory_repository::get_full_vec_archive(
        &mut *conn,
        &invenotry_movement_vec
            .iter()
            .map(|v| v.inventory_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, InventoryFull>>();

    let taxes_map = taxes_repository::get_full_vec_archive(
        &mut *conn,
        &invenotry_movement_vec
            .iter()
            .map(|v| v.tax_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, TaxFull>>();

    let user_map = users_repository::get_vec_archive(
        &mut *conn,
        &invenotry_movement_vec
            .iter()
            .map(|v| v.created_by_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut inventory_movement_full_vec = vec![];

    for inventory_movement in invenotry_movement_vec {
        let inventory = inventory_map
            .get(&inventory_movement.inventory_id)
            .ok_or(RepositoryError::UnexpectedMissingData("inventory"))?
            .clone();
        let tax = taxes_map
            .get(&inventory_movement.tax_id)
            .ok_or(RepositoryError::UnexpectedMissingData("tax"))?
            .clone();

        let created_by = user_map
            .get(&inventory_movement.created_by_id)
            .ok_or(RepositoryError::UnexpectedMissingData("created_by"))?
            .clone();

        inventory_movement_full_vec.push(InventoryMovementFull::from((
            inventory_movement,
            inventory,
            tax,
            created_by,
        )));
    }

    Ok(inventory_movement_full_vec)
}
