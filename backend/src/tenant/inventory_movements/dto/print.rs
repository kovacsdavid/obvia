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
use crate::common::utils::thousand_separated_number_bigdecimal;
use crate::tenant::inventory::dto::print::InventoryFullPrint;
use crate::tenant::inventory_movements::model::InventoryMovementFull;
use crate::tenant::taxes::dto::print::TaxPrint;
use crate::tenant::users::dto::print::UserPrint;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct InventoryMovementPrint {
    pub id: Uuid,
    pub inventory: InventoryFullPrint,
    pub movement_type: String,
    pub quantity: String,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub net_unit_price: Option<String>,
    pub gross_unit_price: Option<String>,
    pub net_total_price: Option<String>,
    pub gross_total_price: Option<String>,
    pub tax: TaxPrint,
    pub movement_date: String,
    pub created_by: UserPrint,
    pub created_at: String,
}

impl From<(InventoryMovementFull, Tz)> for InventoryMovementPrint {
    fn from(
        (
            InventoryMovementFull {
                id,
                inventory,
                movement_type,
                quantity,
                reference_type,
                reference_id,
                unit_price,
                total_price,
                tax,
                movement_date,
                created_by,
                created_at,
            },
            tz,
        ): (InventoryMovementFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");

        let currency_code = &inventory.currency.code;
        let format_amount = |amount: &bigdecimal::BigDecimal| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(amount, 2)
            )
        };
        let net_total_price = total_price.as_ref().map(&format_amount);
        let gross_total_price = total_price
            .as_ref()
            .map(|amount| format_amount(&tax.gross_amount(amount)));
        let gross_unit_price = unit_price
            .as_ref()
            .map(|amount| format_amount(&tax.gross_amount(amount)));
        let quantity = format!(
            "{} {}",
            thousand_separated_number_bigdecimal(&quantity.abs(), 2),
            inventory.product.unit_of_measure.unit_of_measure,
        );

        let net_unit_price = unit_price.map(|v| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&v, 2)
            )
        });
        Self {
            id,
            inventory: (inventory, tz).into(),
            movement_type: Self::map_movement_type(&movement_type),
            quantity,
            reference_type: reference_type.map(|v| Self::map_reference_type(&v)),
            reference_id,
            net_unit_price,
            gross_unit_price,
            net_total_price,
            gross_total_price,
            tax: (tax, tz).into(),
            movement_date: movement_date
                .with_timezone(&tz)
                .format(&date_format_string)
                .to_string(),
            created_by: (created_by, tz).into(),
            created_at: created_at
                .with_timezone(&tz)
                .format(&date_format_string)
                .to_string(),
        }
    }
}

impl InventoryMovementPrint {
    fn map_movement_type(movement_type: &str) -> String {
        match movement_type {
            "in" => "Bevétel",
            "out" => "Kiadás",
            _ => "Ismeretlen művelet",
        }
        .to_string()
    }
    fn map_reference_type(reference_type: &str) -> String {
        match reference_type {
            "worksheets" => "Munkalap",
            _ => "Ismeretlen referencia típus",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::inventory_movements::model::test_inventory_movement_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn material_line_totals_include_applicable_tax() {
        let mut movement = test_inventory_movement_full_builder().build().unwrap();
        movement.quantity = "-2".parse().unwrap();
        movement.unit_price = Some("100".parse().unwrap());
        movement.total_price = Some("200".parse().unwrap());
        let print = InventoryMovementPrint::from((movement.clone(), *TEST_TZ));
        assert_eq!(print.net_total_price.as_deref(), Some("200.00 HUF"));
        assert_eq!(print.gross_total_price.as_deref(), Some("254.00 HUF"));
        assert_eq!(print.net_unit_price.as_deref(), Some("100.00 HUF"));
        assert_eq!(print.gross_unit_price.as_deref(), Some("127.00 HUF"));
        let serialized = serde_json::to_value(&print).unwrap();
        assert_eq!(serialized["net_unit_price"], "100.00 HUF");
        assert!(serialized.get("unit_price").is_none());

        movement.tax.is_rate_applicable = false;
        let print = InventoryMovementPrint::from((movement.clone(), *TEST_TZ));
        assert_eq!(print.gross_total_price.as_deref(), Some("200.00 HUF"));
        assert_eq!(print.gross_unit_price.as_deref(), Some("100.00 HUF"));

        movement.unit_price = None;
        movement.total_price = None;
        let print = InventoryMovementPrint::from((movement, *TEST_TZ));
        assert_eq!(print.net_total_price, None);
        assert_eq!(print.gross_total_price, None);
        assert_eq!(print.net_unit_price, None);
        assert_eq!(print.gross_unit_price, None);
    }

    #[test]
    fn material_line_totals_use_database_rounded_total() {
        let mut movement = test_inventory_movement_full_builder().build().unwrap();
        movement.quantity = "-1.25".parse().unwrap();
        movement.unit_price = Some("0.10".parse().unwrap());
        movement.total_price = Some("0.13".parse().unwrap());

        let print = InventoryMovementPrint::from((movement, *TEST_TZ));
        assert_eq!(print.net_total_price.as_deref(), Some("0.13 HUF"));
        assert_eq!(print.gross_total_price.as_deref(), Some("0.17 HUF"));
    }

    #[test]
    fn test_from_inventory_movements_full() {
        let inventory_movement = test_inventory_movement_full_builder().build().unwrap();
        let InventoryMovementFull {
            id,
            inventory,
            movement_type,
            quantity,
            reference_type,
            reference_id,
            unit_price,
            total_price,
            tax,
            created_by,
            ..
        } = inventory_movement.clone();
        let print = InventoryMovementPrint::from((inventory_movement, *TEST_TZ));

        let currency_code = &inventory.currency.code;
        let gross_unit_price = unit_price.as_ref().map(|amount| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&tax.gross_amount(amount), 2)
            )
        });
        let net_total_price = total_price.as_ref().map(|amount| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(amount, 2)
            )
        });
        let gross_total_price = total_price.as_ref().map(|amount| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&tax.gross_amount(amount), 2)
            )
        });
        let quantity = format!(
            "{} {}",
            thousand_separated_number_bigdecimal(&quantity.abs(), 2),
            inventory.product.unit_of_measure.unit_of_measure,
        );

        let currency_code = &inventory.currency.code;

        let net_unit_price = unit_price.map(|v| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&v, 2)
            )
        });
        let print_expected = InventoryMovementPrint {
            id,
            inventory: (inventory, *TEST_TZ).into(),
            movement_type: InventoryMovementPrint::map_movement_type(&movement_type),
            quantity,
            reference_type: reference_type.map(|v| InventoryMovementPrint::map_reference_type(&v)),
            reference_id,
            net_unit_price,
            gross_unit_price,
            net_total_price,
            gross_total_price,
            tax: (tax, *TEST_TZ).into(),
            movement_date: TEST_TIME_TZ.clone(),
            created_by: (created_by, *TEST_TZ).into(),
            created_at: TEST_TIME_TZ.clone(),
        };
        assert_eq!(print, print_expected);
    }
}
