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
use crate::tenant::products::model::UnitOfMeasure;
use crate::tenant::services::model::ServiceFull;
use crate::tenant::taxes::dto::print::TaxPrint;
use crate::tenant::users::dto::print::UserPrint;
use bigdecimal::BigDecimal;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct ServicesFullPrint {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub default_price: Option<BigDecimal>,
    pub default_tax: Option<TaxPrint>,
    pub currency: Option<String>,
    pub status: String,
    pub created_by: UserPrint,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub unit_of_measure: String,
}

impl From<(ServiceFull, Tz)> for ServicesFullPrint {
    fn from(
        (
            ServiceFull {
                id,
                name,
                description,
                default_price,
                default_tax,
                currency,
                status,
                created_by,
                created_at,
                updated_at,
                deleted_at,
                unit_of_measure:
                    UnitOfMeasure {
                        unit_of_measure, ..
                    },
            },
            tz,
        ): (ServiceFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            name,
            description,
            default_price,
            default_tax: default_tax.map(|v| (v, tz).into()),
            currency: currency.map(|v| v.code),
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
            unit_of_measure,
        }
    }
}

impl ServicesFullPrint {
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
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::services::model::tests::test_service_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_service_full() {
        let service = test_service_full_builder().build().unwrap();
        let ServiceFull {
            id,
            name,
            description,
            default_price,
            default_tax,
            currency,
            status,
            created_by,
            unit_of_measure: UnitOfMeasure {
                unit_of_measure, ..
            },
            ..
        } = service.clone();
        let print = ServicesFullPrint::from((service, *TEST_TZ));
        let print_expected = ServicesFullPrint {
            id,
            name,
            description,
            default_price,
            default_tax: default_tax.map(|v| (v, *TEST_TZ).into()),
            currency: currency.map(|v| v.code),
            status: ServicesFullPrint::map_status(&status),
            created_by: (created_by, *TEST_TZ).into(),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
            unit_of_measure,
        };

        assert_eq!(print, print_expected);
    }
}
