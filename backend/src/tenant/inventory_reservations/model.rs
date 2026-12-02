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
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::tenant::{inventory::model::InventoryFull, users::model::User};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
pub struct InventoryReservation {
    pub id: Uuid,
    pub inventory_id: Uuid,
    pub quantity: BigDecimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reserved_until: Option<DateTime<Utc>>,
    pub status: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
pub struct InventoryReservationFull {
    pub id: Uuid,
    pub inventory: InventoryFull,
    pub quantity: BigDecimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reserved_until: Option<DateTime<Utc>>,
    pub status: String,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<(InventoryReservation, InventoryFull, User)> for InventoryReservationFull {
    fn from(
        (inventory_reservation, inventory, created_by): (InventoryReservation, InventoryFull, User),
    ) -> Self {
        Self {
            id: inventory_reservation.id,
            inventory,
            quantity: inventory_reservation.quantity,
            reference_type: inventory_reservation.reference_type,
            reference_id: inventory_reservation.reference_id,
            reserved_until: inventory_reservation.reserved_until,
            status: inventory_reservation.status,
            created_by,
            created_at: inventory_reservation.created_at,
            updated_at: inventory_reservation.updated_at,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::{
        common::TEST_TIME,
        tenant::{
            inventory::model::tests::test_inventory_full_builder,
            users::model::tests::test_user_builder,
        },
    };

    use super::*;

    pub fn test_inventory_reservation_full_builder() -> InventoryReservationFullBuilder {
        let mut builder = InventoryReservationFullBuilder::default();
        builder
            .id(Uuid::now_v7())
            .inventory(test_inventory_full_builder().build().unwrap())
            .quantity("10".parse().unwrap())
            .reference_type(Some("worksheets".to_string()))
            .reference_id(Some(Uuid::now_v7()))
            .reserved_until(Some(*TEST_TIME))
            .status("active".to_string())
            .created_by(test_user_builder().build().unwrap())
            .created_at(*TEST_TIME)
            .updated_at(*TEST_TIME);

        builder
    }
}
