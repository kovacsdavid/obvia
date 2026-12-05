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
use crate::tenant::inventory::model::InventoryFull;
use crate::tenant::inventory::repository as inventory_repository;
use crate::tenant::inventory_reservations::dto::user_input::InventoryReservationUserInput;
use crate::tenant::inventory_reservations::model::{
    InventoryReservation, InventoryReservationFull,
};
use crate::tenant::inventory_reservations::types::{
    InventoryReservationFilterBy, InventoryReservationOrderBy,
};
use crate::tenant::users::model::User;
use crate::tenant::users::repository as users_repository;
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait InventoryReservationsRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> RepositoryResult<InventoryReservation>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<InventoryReservationFull>;
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<InventoryReservationOrderBy, InventoryReservationFilterBy>,
        inventory_id: Uuid,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryReservationFull>)>;
    async fn insert(
        &self,
        inventory_reservation_user_input: InventoryReservationUserInput,
        sub: Uuid,
    ) -> RepositoryResult<InventoryReservation>;
    async fn update(
        &self,
        inventory_reservation_user_input: &InventoryReservationUserInput,
    ) -> RepositoryResult<InventoryReservation>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl InventoryReservationsRepository for PgPool {
    async fn get(&self, id: Uuid) -> RepositoryResult<InventoryReservation> {
        let mut conn = self.acquire().await?;
        get(&mut *conn, id).await
    }
    async fn get_full(&self, id: Uuid) -> RepositoryResult<InventoryReservationFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut *conn, id).await
    }

    async fn get_paged(
        &self,
        query_params: &ResourceQuery<InventoryReservationOrderBy, InventoryReservationFilterBy>,
        inventory_id: Uuid,
    ) -> RepositoryResult<(PaginatorMeta, Vec<InventoryReservationFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"
                    SELECT COUNT(*)
                    FROM inventory_reservations
                    WHERE inventory_id = $1
                        AND ($2::TEXT IS NULL OR inventory_reservations.{filter_by}::TEXT ILIKE '%' || $2 || '%')
                    "#,
                )))
                .bind(inventory_id)
                .bind(value_unchecked)
                .fetch_one(&mut *conn)
                .await?
            }
            (_, _) => {
                sqlx::query_as(
                    r#"
                    SELECT COUNT(*)
                    FROM inventory_reservations
                    WHERE inventory_id = $1
                    "#,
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
                format!("ORDER BY inventory_reservations.{order_by} {order}")
            }
            (_, _) => "ORDER BY inventory_reservations.updated_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let inventory_reservation_vec = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let query = format!(
                    r#"
                        SELECT *
                        FROM inventory_reservations
                        WHERE inventory_reservations.inventory_id = $1
                            AND ($2::TEXT IS NULL OR inventory_reservations.{filter_by}::TEXT ILIKE '%' || $2 || '%')
                        {order_by_clause}
                        LIMIT $3
                        OFFSET $4
                    "#
                );

                sqlx::query_as::<_, InventoryReservation>(AssertSqlSafe(query))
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
                        FROM inventory_reservations
                        WHERE inventory_reservations.inventory_id = $1
                        {order_by_clause}
                        LIMIT $2
                        OFFSET $3
                    "#
                );

                sqlx::query_as::<_, InventoryReservation>(AssertSqlSafe(query))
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
            load_related_vec(&mut *conn, inventory_reservation_vec).await?,
        ))
    }

    async fn insert(
        &self,
        inventory_reservation_user_input: InventoryReservationUserInput,
        sub: Uuid,
    ) -> RepositoryResult<InventoryReservation> {
        let reference_type = match &inventory_reservation_user_input.reference_type {
            Some(v) => Some(v.as_str()?),
            None => None,
        };
        Ok(sqlx::query_as::<_, InventoryReservation>(
            r#"
            INSERT INTO inventory_reservations (
                inventory_id, quantity, reference_type, reference_id, reserved_until,
                status, created_by_id
            ) VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#,
        )
        .bind(inventory_reservation_user_input.inventory_id.as_uuid()?)
        .bind(inventory_reservation_user_input.quantity.as_f64()?)
        .bind(reference_type)
        .bind(inventory_reservation_user_input.reference_id.as_uuid())
        .bind(
            inventory_reservation_user_input
                .reserved_until
                .as_date_naive()?,
        )
        .bind(inventory_reservation_user_input.status.as_str()?)
        .bind(sub)
        .fetch_one(self)
        .await?)
    }
    async fn update(
        &self,
        _inventory_reservation_user_input: &InventoryReservationUserInput,
    ) -> RepositoryResult<InventoryReservation> {
        // TODO: implement this function!
        todo!()
    }
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        let _ = sqlx::query(
            r#"
            DELETE FROM inventory_reservations WHERE id = $1
            "#,
        )
        .bind(id)
        .execute(self)
        .await?;
        Ok(())
    }
}

// NOTE there is no deleted_at on this table so no archive fns needed
pub async fn get(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<InventoryReservation> {
    Ok(sqlx::query_as::<_, InventoryReservation>(
        r#"
            SELECT *
            FROM inventory_reservations
            WHERE id = $1
            "#,
    )
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn get_full(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<InventoryReservationFull> {
    let inventory_reservation = get(&mut *conn, id).await?;
    load_related(&mut *conn, inventory_reservation).await
}

async fn load_related(
    conn: &mut sqlx::PgConnection,
    inventory_reservation: InventoryReservation,
) -> RepositoryResult<InventoryReservationFull> {
    let inventory =
        inventory_repository::get_full_archive(&mut *conn, inventory_reservation.inventory_id)
            .await?;

    let created_by = users_repository::get(&mut *conn, inventory_reservation.created_by_id).await?;

    Ok(InventoryReservationFull::from((
        inventory_reservation,
        inventory,
        created_by,
    )))
}

async fn load_related_vec(
    conn: &mut sqlx::PgConnection,
    inventory_reservations: Vec<InventoryReservation>,
) -> RepositoryResult<Vec<InventoryReservationFull>> {
    let inventory_map = inventory_repository::get_full_vec_archive(
        &mut *conn,
        &inventory_reservations
            .iter()
            .map(|v| v.inventory_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, InventoryFull>>();

    let user_map = users_repository::get_vec(
        &mut *conn,
        &inventory_reservations
            .iter()
            .map(|v| v.created_by_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut inventory_reservation_full_vec = vec![];

    for inventory_reservation in inventory_reservations {
        let inventory = inventory_map
            .get(&inventory_reservation.inventory_id)
            .ok_or(RepositoryError::UnexpectedMissingData("inventory"))?
            .clone();

        let created_by = user_map
            .get(&inventory_reservation.created_by_id)
            .ok_or(RepositoryError::UnexpectedMissingData("inventory"))?
            .clone();
        inventory_reservation_full_vec.push(InventoryReservationFull::from((
            inventory_reservation,
            inventory,
            created_by,
        )))
    }

    Ok(inventory_reservation_full_vec)
}
