/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2026 Kovács Dávid <kapcsolat@kovacsdavid.dev>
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

use crate::common::CommonBuilderError;
use crate::tenant::users::dto::print::UserPrint;
use bigdecimal::BigDecimal;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

use crate::tenant::{
    inventory::model::InventoryFull, products::dto::print::ProductsPrint,
    warehouses::dto::print::WarehousePrint,
};

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct InventoryFullPrint {
    pub id: Uuid,
    pub product: ProductsPrint,
    pub warehouse: WarehousePrint,
    pub quantity_on_hand: BigDecimal,
    pub quantity_reserved: BigDecimal,
    pub quantity_available: BigDecimal,
    pub minimum_stock: Option<BigDecimal>,
    pub maximum_stock: Option<BigDecimal>,
    pub currency: String,
    pub status: String,
    pub created_by: UserPrint,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<(InventoryFull, Tz)> for InventoryFullPrint {
    fn from(
        (
            InventoryFull {
                id,
                product,
                warehouse,
                quantity_on_hand,
                quantity_reserved,
                quantity_available,
                minimum_stock,
                maximum_stock,
                currency,
                status,
                created_by,
                created_at,
                updated_at,
                deleted_at,
            },
            tz,
        ): (InventoryFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            product: (product, tz).into(),
            warehouse: (warehouse, tz).into(),
            quantity_on_hand,
            quantity_reserved,
            quantity_available,
            minimum_stock,
            maximum_stock,
            currency: currency.name,
            status: Self::map_status(&status),
            created_by: (created_by, tz).into(),
            created_at: created_at
                .with_timezone(&tz)
                .format(&date_format_string)
                .to_string(),
            updated_at: updated_at
                .with_timezone(&tz)
                .format(&date_format_string)
                .to_string(),
            deleted_at: deleted_at
                .map(|v| v.with_timezone(&tz).format(&date_format_string).to_string()),
        }
    }
}

impl InventoryFullPrint {
    fn map_status(status: &str) -> String {
        match status {
            "active" => "Aktív",
            "discontinued" => "Kivezetett",
            "inactive" => "Inaktív",
            _ => "Ismeretlen státusz",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::inventory::model::tests::test_inventory_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_inventory_resolved() {
        let inventory = test_inventory_full_builder().build().unwrap();
        let InventoryFull {
            id,
            product,
            warehouse,
            quantity_on_hand,
            quantity_reserved,
            quantity_available,
            minimum_stock,
            maximum_stock,
            currency,
            status,
            created_by,
            ..
        } = inventory.clone();

        let print = InventoryFullPrint::from((inventory, *TEST_TZ));
        let print_expected = InventoryFullPrint {
            id,
            product: (product, *TEST_TZ).into(),
            warehouse: (warehouse, *TEST_TZ).into(),
            quantity_on_hand,
            quantity_reserved,
            quantity_available,
            minimum_stock,
            maximum_stock,
            currency: currency.name,
            status: InventoryFullPrint::map_status(&status),
            created_by: (created_by, *TEST_TZ).into(),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
        };

        assert_eq!(print, print_expected);
    }
}
