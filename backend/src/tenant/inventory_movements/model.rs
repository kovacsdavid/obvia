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

use crate::tenant::{inventory::model::InventoryFull, taxes::model::TaxFull, users::model::User};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
pub struct InventoryMovement {
    pub id: Uuid,
    pub inventory_id: Uuid,
    pub movement_type: String,
    pub quantity: BigDecimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub unit_price: Option<BigDecimal>,
    pub total_price: Option<BigDecimal>,
    pub tax_id: Uuid,
    pub movement_date: DateTime<Utc>,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
pub struct InventoryMovementFull {
    pub id: Uuid,
    pub inventory: InventoryFull,
    pub movement_type: String,
    pub quantity: BigDecimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub unit_price: Option<BigDecimal>,
    pub total_price: Option<BigDecimal>,
    pub tax: TaxFull,
    pub movement_date: DateTime<Utc>,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
}

impl From<(InventoryMovement, InventoryFull, TaxFull, User)> for InventoryMovementFull {
    fn from(
        (inventory_movement, inventory, tax, created_by): (
            InventoryMovement,
            InventoryFull,
            TaxFull,
            User,
        ),
    ) -> Self {
        Self {
            id: inventory_movement.id,
            inventory,
            movement_type: inventory_movement.movement_type,
            quantity: inventory_movement.quantity,
            reference_type: inventory_movement.reference_type,
            reference_id: inventory_movement.reference_id,
            unit_price: inventory_movement.unit_price,
            total_price: inventory_movement.total_price,
            tax,
            movement_date: inventory_movement.movement_date,
            created_by,
            created_at: inventory_movement.created_at,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::{
        common::TEST_TIME,
        tenant::{
            inventory::model::tests::test_inventory_full_builder,
            taxes::model::tests::test_tax_full_builder, users::model::tests::test_user_builder,
        },
    };

    use super::*;

    pub fn test_inventory_movement_full_builder() -> InventoryMovementFullBuilder {
        let mut builder = InventoryMovementFullBuilder::default();
        builder
            .id(Uuid::now_v7())
            .inventory(test_inventory_full_builder().build().unwrap())
            .movement_type("in".to_string())
            .quantity("10".parse().expect("could not parse quantity"))
            .reference_type(Some("worksheets".to_string()))
            .reference_id(Some(Uuid::now_v7()))
            .unit_price(Some("20".parse().expect("could not parse unit_price")))
            .total_price(Some("30".parse().expect("could not parse total_price")))
            .tax(test_tax_full_builder().build().unwrap())
            .movement_date(*TEST_TIME)
            .created_by(test_user_builder().build().unwrap())
            .created_at(*TEST_TIME);

        builder
    }
}
