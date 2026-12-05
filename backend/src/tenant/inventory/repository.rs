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
use crate::common::model::SelectOption;
use crate::common::query_parser::ResourceQuery;
use crate::tenant::currencies::{model::Currency, repository as currency_repository};
use crate::tenant::inventory::dto::user_input::InventoryUserInput;
use crate::tenant::inventory::model::{Inventory, InventoryFull};
use crate::tenant::inventory::types::inventory::{InventoryFilterBy, InventoryOrderBy};
use crate::tenant::products::{model::ProductFull, repository as products_repository};
use crate::tenant::users::{model::User, repository as users_repository};
use crate::tenant::warehouses::{model::WarehouseFull, repository as warehouses_repository};
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait InventoryRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> RepositoryResult<Inventory>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<InventoryFull>;
    async fn get_full_vec(&self, ids: &[Uuid]) -> RepositoryResult<Vec<InventoryFull>>;
    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<InventoryOrderBy, InventoryFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryFull>)>;
    async fn insert(
        &self,
        inventory_user_input: &InventoryUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Inventory>;
    async fn update(
        &self,
        inventory_user_input: &InventoryUserInput,
    ) -> RepositoryResult<Inventory>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl InventoryRepository for PgPool {
    async fn get(&self, id: Uuid) -> RepositoryResult<Inventory> {
        let mut conn = self.acquire().await?;
        get(&mut *conn, id).await
    }
    async fn get_full(&self, id: Uuid) -> RepositoryResult<InventoryFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut *conn, id).await
    }

    async fn get_full_vec(&self, ids: &[Uuid]) -> RepositoryResult<Vec<InventoryFull>> {
        let mut conn = self.acquire().await?;
        get_full_vec(&mut *conn, ids).await
    }

    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            r#"
            SELECT
                inventory.id::VARCHAR as value,
                products.name || ' (Raktáron: ' || inventory.quantity_on_hand || ' - Lefoglalt: ' || inventory.quantity_reserved || ' - Elérhető: ' || inventory.quantity_available || ')' as title
                FROM inventory
                LEFT JOIN products ON inventory.product_id = products.id
                WHERE inventory.deleted_at IS NULL
                ORDER BY products.name
            "#,
        )
        .fetch_all(self)
        .await?)
    }

    async fn get_paged(
        &self,
        query_params: &ResourceQuery<InventoryOrderBy, InventoryFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let filter_by = match filter_by {
                    "product" => "products.name",
                    _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
                };
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM inventory
                        LEFT JOIN products ON inventory.product_id = products.id
                        WHERE inventory.deleted_at IS NULL
                            AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $1 || '%')
                    "#
                )))
                .bind(value_unchecked)
                .fetch_one(&mut *conn)
                .await?
            }
            (_, _) => {
                sqlx::query_as("SELECT COUNT(*) FROM inventory WHERE deleted_at IS NULL")
                    .fetch_one(&mut *conn)
                    .await?
            }
        };

        let order_by_clause = match (
            query_params.ordering().order_by(), // Security: ValueObject
            query_params.ordering().order(),    // Security: enum
        ) {
            (Some(order_by), Some(order)) => format!("ORDER BY inventory.{order_by} {order}"),
            (_, _) => "ORDER BY inventory.updated_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let inventory_vec = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let filter_by = match filter_by {
                    "product" => "products.name",
                    _ => return Err(RepositoryError::InvalidInput("filter_by".to_string())),
                };
                let sql = format!(
                    r#"
                    SELECT *
                    FROM inventory
                    WHERE inventory.deleted_at IS NULL
                        AND ($1::TEXT IS NULL OR {filter_by}::TEXT ILIKE '%' || $1 || '%')
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, Inventory>(AssertSqlSafe(sql))
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (_, _) => {
                let sql = format!(
                    r#"
                    SELECT *
                    FROM inventory
                    WHERE inventory.deleted_at IS NULL
                    {order_by_clause}
                    LIMIT $1
                    OFFSET $2
                    "#
                );

                sqlx::query_as::<_, Inventory>(AssertSqlSafe(sql))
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
            load_related_vec(&mut *conn, inventory_vec).await?,
        ))
    }
    async fn insert(
        &self,
        inventory_user_input: &InventoryUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Inventory> {
        Ok(sqlx::query_as::<_, Inventory>(
            "INSERT INTO inventory (product_id, warehouse_id, minimum_stock, maximum_stock, currency_code, status, created_by_id)\
             VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *"
        )
            .bind(inventory_user_input.product_id.as_uuid()?)
            .bind(inventory_user_input.warehouse_id.as_uuid()?)
            .bind(inventory_user_input.minimum_stock.as_i32())
            .bind(inventory_user_input.maximum_stock.as_i32())
            .bind(inventory_user_input.currency_code.as_str()?)
            .bind(inventory_user_input.status.as_str()?)
            .bind(sub)
            .fetch_one(self)
            .await?
        )
    }

    async fn update(
        &self,
        inventory_user_input: &InventoryUserInput,
    ) -> RepositoryResult<Inventory> {
        Ok(sqlx::query_as::<_, Inventory>(
            r#"
            UPDATE inventory
            SET product_id = $1,
                warehouse_id = $2,
                minimum_stock = $3,
                maximum_stock = $4,
                currency_code = $5,
                status = $6
            WHERE id = $7
                AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(inventory_user_input.product_id.as_uuid()?)
        .bind(inventory_user_input.warehouse_id.as_uuid()?)
        .bind(inventory_user_input.minimum_stock.as_i32())
        .bind(inventory_user_input.maximum_stock.as_i32())
        .bind(inventory_user_input.currency_code.as_str()?)
        .bind(inventory_user_input.status.as_str()?)
        .bind(inventory_user_input.id.as_uuid())
        .fetch_one(self)
        .await?)
    }

    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        sqlx::query(
            r#"
            UPDATE inventory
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

pub async fn get(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<Inventory> {
    Ok(sqlx::query_as::<_, Inventory>(
        r#"
            SELECT *
            FROM inventory
            WHERE inventory.deleted_at IS NULL
                AND inventory.id = $1
            "#,
    )
    .bind(id)
    .fetch_one(&mut *conn)
    .await?)
}

pub async fn get_archive(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<Inventory> {
    Ok(sqlx::query_as::<_, Inventory>(
        r#"
            SELECT *
            FROM inventory
            WHERE inventory.id = $1
            "#,
    )
    .bind(id)
    .fetch_one(&mut *conn)
    .await?)
}

pub async fn get_vec(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<Inventory>> {
    Ok(sqlx::query_as::<_, Inventory>(
        r#"
            SELECT *
            FROM inventory
            WHERE inventory.deleted_at IS NULL
                AND inventory.id = ANY($1)
            "#,
    )
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?)
}

pub async fn get_vec_archive(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<Inventory>> {
    Ok(sqlx::query_as::<_, Inventory>(
        r#"
            SELECT *
            FROM inventory
            WHERE inventory.id = ANY($1)
            "#,
    )
    .bind(ids)
    .fetch_all(&mut *conn)
    .await?)
}

pub async fn get_full(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<InventoryFull> {
    let inventory = get(&mut *conn, id).await?;
    load_related(&mut *conn, inventory).await
}

pub async fn get_full_archive(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<InventoryFull> {
    let inventory = get_archive(&mut *conn, id).await?;
    load_related(&mut *conn, inventory).await
}

pub async fn get_full_vec(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<InventoryFull>> {
    let inventory_vec = get_vec(&mut *conn, ids).await?;
    load_related_vec(&mut *conn, inventory_vec).await
}

pub async fn get_full_vec_archive(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<InventoryFull>> {
    let inventory_vec = get_vec_archive(&mut *conn, ids).await?;
    load_related_vec(&mut *conn, inventory_vec).await
}

async fn load_related(
    conn: &mut sqlx::PgConnection,
    inventory: Inventory,
) -> RepositoryResult<InventoryFull> {
    let product = products_repository::get_full_archive(&mut *conn, inventory.product_id).await?;
    let warehouse =
        warehouses_repository::get_full_archive(&mut *conn, inventory.product_id).await?;
    let currency = currency_repository::get(&mut *conn, &inventory.currency_code).await?;
    let created_by = users_repository::get_archive(&mut *conn, inventory.created_by_id).await?;

    Ok(InventoryFull::from((
        inventory, product, warehouse, currency, created_by,
    )))
}

async fn load_related_vec(
    conn: &mut sqlx::PgConnection,
    inventory_vec: Vec<Inventory>,
) -> RepositoryResult<Vec<InventoryFull>> {
    let product_map = products_repository::get_full_vec_archive(
        &mut *conn,
        &inventory_vec
            .iter()
            .map(|v| v.product_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, ProductFull>>();
    let warehouse_map = warehouses_repository::get_full_vec_archive(
        &mut *conn,
        &inventory_vec
            .iter()
            .map(|v| v.product_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, WarehouseFull>>();
    let currency_map = currency_repository::get_vec(
        &mut *conn,
        &inventory_vec
            .iter()
            .map(|v| v.currency_code.as_str())
            .collect::<Vec<&str>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.code.clone(), v))
    .collect::<HashMap<String, Currency>>();
    let created_by_map = users_repository::get_vec_archive(
        &mut *conn,
        &inventory_vec
            .iter()
            .map(|v| v.created_by_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut inventory_full_vec = vec![];

    for inventory in inventory_vec {
        let product = product_map
            .get(&inventory.product_id)
            .ok_or(RepositoryError::UnexpectedMissingData("product"))?
            .clone();
        let warehouse = warehouse_map
            .get(&inventory.warehouse_id)
            .ok_or(RepositoryError::UnexpectedMissingData("warehouse"))?
            .clone();
        let currency = currency_map
            .get(&inventory.currency_code)
            .ok_or(RepositoryError::UnexpectedMissingData("currency"))?
            .clone();
        let created_by = created_by_map
            .get(&inventory.created_by_id)
            .ok_or(RepositoryError::UnexpectedMissingData("created_by"))?
            .clone();
        inventory_full_vec.push(InventoryFull::from((
            inventory, product, warehouse, currency, created_by,
        )))
    }

    Ok(inventory_full_vec)
}
