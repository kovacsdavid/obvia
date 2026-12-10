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
use crate::tenant::warehouses::model::WarehouseFull;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct WarehouseFullPrint {
    pub id: Uuid,
    pub name: String,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub status: String,
    pub created_by: UserPrint,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<(WarehouseFull, Tz)> for WarehouseFullPrint {
    fn from(
        (
            WarehouseFull {
                id,
                name,
                contact_name,
                contact_phone,
                status,
                created_by,
                created_at,
                updated_at,
                deleted_at,
            },
            tz,
        ): (WarehouseFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            name,
            contact_name,
            contact_phone,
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

impl WarehouseFullPrint {
    fn map_status(status: &str) -> String {
        match status {
            "active" => "Aktív",
            "inactive" => "Inaktív",
            "maintenance" => "Karbantartás alatt",
            "closed" => "Véglegesen bezárt",
            _ => "Ismeretlen státusz",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::warehouses::model::tests::test_warehouse_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_warehouse_resolved() {
        let warehouse_full = test_warehouse_full_builder().build().unwrap();
        let WarehouseFull {
            id,
            name,
            contact_name,
            contact_phone,
            status,
            created_by,
            ..
        } = warehouse_full.clone();
        let print = WarehouseFullPrint::from((warehouse_full, *TEST_TZ));
        let print_expected = WarehouseFullPrint {
            id,
            name,
            contact_name,
            contact_phone,
            status: WarehouseFullPrint::map_status(&status),
            created_by: (created_by, *TEST_TZ).into(),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
        };

        assert_eq!(print, print_expected);
    }
}
