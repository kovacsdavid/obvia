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
use crate::tenant::address::dto::print::AddressPrint;
use crate::tenant::customers::model::CustomerFull;
use crate::tenant::users::dto::print::UserPrint;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct CustomerFullPrint {
    id: Uuid,
    name: String,
    contact_name: Option<String>,
    email: Option<String>,
    phone_number: Option<String>,
    status: String,
    customer_type: String,
    created_by: UserPrint,
    billing_address: Option<AddressPrint>,
    mailing_address: Option<AddressPrint>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<(CustomerFull, Tz)> for CustomerFullPrint {
    fn from(
        (
            CustomerFull {
                id,
                name,
                contact_name,
                email,
                phone_number,
                status,
                customer_type,
                created_by,
                created_at,
                updated_at,
                deleted_at,
                billing_address,
                mailing_address,
            },
            tz,
        ): (CustomerFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            name,
            contact_name,
            email,
            phone_number,
            status: Self::map_status(&status),
            customer_type: Self::map_customer_type(&customer_type),
            created_by: (created_by, tz).into(),
            billing_address: billing_address.map(|v| (v, tz).into()),
            mailing_address: mailing_address.map(|v| (v, tz).into()),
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

impl CustomerFullPrint {
    fn map_status(status: &str) -> String {
        match status {
            "active" => "Aktív",
            "lead" => "Érdeklődő",
            "prospect" => "Lehetséges vevő",
            "inactive" => "Inaktív",
            _ => "Ismeretlen státusz",
        }
        .to_string()
    }
    fn map_customer_type(customer_type: &str) -> String {
        match customer_type {
            "natural" => "Természetes személy",
            "legal" => "Jogi személy",
            _ => "Ismeretlen típus",
        }
        .to_string()
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::customers::model::tests::test_customer_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_customer_resolved() {
        let customer_full = test_customer_full_builder().build().unwrap();
        let CustomerFull {
            id,
            name,
            contact_name,
            email,
            phone_number,
            status,
            created_by,
            ..
        } = customer_full.clone();
        let customer_resolved_print = CustomerFullPrint::from((customer_full, *TEST_TZ));
        let customer_resolved_print_expected = CustomerFullPrint {
            id,
            name,
            contact_name,
            email,
            phone_number,
            status: CustomerFullPrint::map_status(&status),
            customer_type: "Természetes személy".to_string(),
            created_by: (created_by, *TEST_TZ).into(),
            billing_address: None,
            mailing_address: None,
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
        };

        assert_eq!(customer_resolved_print, customer_resolved_print_expected);
    }
}
