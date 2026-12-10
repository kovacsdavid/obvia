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
use crate::tenant::products::model::ProductFull;
use crate::tenant::users::dto::print::UserPrint;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct ProductsPrint {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub unit_of_measure: String,
    pub status: String,
    pub created_by: UserPrint,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<(ProductFull, Tz)> for ProductsPrint {
    fn from(
        (
            ProductFull {
                id,
                name,
                description,
                unit_of_measure,
                status,
                created_by,
                created_at,
                updated_at,
                deleted_at,
            },
            tz,
        ): (ProductFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            name,
            description,
            unit_of_measure: unit_of_measure.unit_of_measure,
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

impl ProductsPrint {
    fn map_status(status: &str) -> String {
        match status {
            "active" => "Aktív",
            "inactive" => "Inaktív",
            _ => "Ismeretlen státusz",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::products::model::tests::test_product_full_builder,
    };

    use super::*;

    #[test]
    fn test_from_product_resolved() {
        let product_full = test_product_full_builder().build().unwrap();
        let ProductFull {
            id,
            name,
            description,
            unit_of_measure,
            status,
            created_by,
            ..
        } = product_full.clone();
        let print = ProductsPrint::from((product_full, *TEST_TZ));
        let print_expected = ProductsPrint {
            id,
            name,
            description,
            unit_of_measure: unit_of_measure.unit_of_measure,
            status: ProductsPrint::map_status(&status),
            created_by: UserPrint::from((created_by, *TEST_TZ)),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
        };

        assert_eq!(print, print_expected);
    }
}
