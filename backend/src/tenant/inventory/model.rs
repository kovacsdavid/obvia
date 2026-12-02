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

use crate::tenant::{
    currencies::model::Currency, products::model::ProductFull, users::model::User,
    warehouses::model::WarehouseFull,
};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, utoipa::ToSchema)]
pub struct Inventory {
    pub id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity_on_hand: BigDecimal,
    pub quantity_reserved: BigDecimal,
    pub quantity_available: BigDecimal,
    pub minimum_stock: Option<BigDecimal>,
    pub maximum_stock: Option<BigDecimal>,
    pub currency_code: String,
    pub status: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
pub struct InventoryFull {
    pub id: Uuid,
    pub product: ProductFull,
    pub warehouse: WarehouseFull,
    pub quantity_on_hand: BigDecimal,
    pub quantity_reserved: BigDecimal,
    pub quantity_available: BigDecimal,
    pub minimum_stock: Option<BigDecimal>,
    pub maximum_stock: Option<BigDecimal>,
    pub currency: Currency,
    pub status: String,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<(Inventory, ProductFull, WarehouseFull, Currency, User)> for InventoryFull {
    fn from(
        (inventory, product, warehouse, currency, created_by): (
            Inventory,
            ProductFull,
            WarehouseFull,
            Currency,
            User,
        ),
    ) -> Self {
        Self {
            id: inventory.id,
            product,
            warehouse,
            quantity_on_hand: inventory.quantity_on_hand,
            quantity_reserved: inventory.quantity_reserved,
            quantity_available: inventory.quantity_available,
            minimum_stock: inventory.minimum_stock,
            maximum_stock: inventory.maximum_stock,
            currency,
            status: inventory.status,
            created_by,
            created_at: inventory.created_at,
            updated_at: inventory.updated_at,
            deleted_at: inventory.deleted_at,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::{
        common::TEST_TIME,
        tenant::{
            currencies::model::tests::test_currency_builder,
            products::model::tests::test_product_full_builder,
            users::model::tests::test_user_builder,
            warehouses::model::tests::test_warehouse_full_builder,
        },
    };

    use super::*;

    pub fn test_inventory_full_builder() -> InventoryFullBuilder {
        let mut builder = InventoryFullBuilder::default();
        builder
            .id(Uuid::now_v7())
            .product(test_product_full_builder().build().unwrap())
            .warehouse(test_warehouse_full_builder().build().unwrap())
            .warehouse(test_warehouse_full_builder().build().unwrap())
            .quantity_on_hand("10".parse().unwrap())
            .quantity_reserved("20".parse().unwrap())
            .quantity_available("30".parse().unwrap())
            .maximum_stock(None)
            .minimum_stock(None)
            .currency(test_currency_builder().build().unwrap())
            .status("active".to_string())
            .created_by(test_user_builder().build().unwrap())
            .created_at(*TEST_TIME)
            .updated_at(*TEST_TIME)
            .deleted_at(None);

        builder
    }
}
