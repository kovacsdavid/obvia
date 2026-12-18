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

use crate::tenant::inventory_reservations::model::InventoryReservationFull;
use crate::tenant::users::dto::print::UserPrint;
use crate::{common::CommonBuilderError, tenant::inventory::dto::print::InventoryFullPrint};
use bigdecimal::BigDecimal;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct InventoryReservationPrint {
    pub id: Uuid,
    pub inventory: InventoryFullPrint,
    pub quantity: BigDecimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub reserved_until: Option<String>,
    pub status: String,
    pub created_by: UserPrint,
    pub created_at: String,
    pub updated_at: String,
}

impl From<(InventoryReservationFull, Tz)> for InventoryReservationPrint {
    fn from(
        (
            InventoryReservationFull {
                id,
                inventory,
                quantity,
                reference_type,
                reference_id,
                reserved_until,
                status,
                created_by,
                created_at,
                updated_at,
            },
            tz,
        ): (InventoryReservationFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            inventory: (inventory, tz).into(),
            quantity,
            reference_type: reference_type.map(|v| Self::map_reference_type(&v)),
            reference_id,
            reserved_until: reserved_until
                .map(|v| v.with_timezone(&tz).format(&date_format_string).to_string()),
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
        }
    }
}

impl InventoryReservationPrint {
    fn map_status(status: &str) -> String {
        match status {
            "active" => "Aktív",
            "fulfilled" => "Teljesített",
            "cancelled" => "Lemondott",
            "expired" => "Lejárt",
            _ => "Ismeretlen státusz",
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
        tenant::inventory_reservations::model::test_inventory_reservation_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_inventory_reservation_full() {
        let inventory_reservation = test_inventory_reservation_full_builder().build().unwrap();
        let InventoryReservationFull {
            id,
            inventory,
            quantity,
            reference_type,
            reference_id,
            status,
            created_by,
            ..
        } = inventory_reservation.clone();
        let print = InventoryReservationPrint::from((inventory_reservation, *TEST_TZ));
        let print_expected = InventoryReservationPrint {
            id,
            inventory: (inventory, *TEST_TZ).into(),
            quantity,
            reference_type: reference_type
                .map(|v| InventoryReservationPrint::map_reference_type(&v)),
            reference_id,
            reserved_until: Some(TEST_TIME_TZ.clone()),
            status: InventoryReservationPrint::map_status(&status),
            created_by: (created_by, *TEST_TZ).into(),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
        };

        assert_eq!(print, print_expected);
    }
}
