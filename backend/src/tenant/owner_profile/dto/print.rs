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
use crate::tenant::owner_profile::model::OwnerProfileFull;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug)]
pub struct PrintWithOwner<T> {
    #[serde(flatten)]
    pub data: T,
    pub owner_profile: OwnerProfilePrint,
}

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct OwnerProfilePrint {
    id: Uuid,
    name: String,
    contact_name: Option<String>,
    email: String,
    website: Option<String>,
    document_prefix: Option<String>,
    phone_number: Option<String>,
    owner_profile_type: String,
    billing_address: Option<AddressPrint>,
    mailing_address: Option<AddressPrint>,
    created_at: String,
    updated_at: String,
}

impl From<(OwnerProfileFull, Tz)> for OwnerProfilePrint {
    fn from(
        (
            OwnerProfileFull {
                id,
                name,
                contact_name,
                email,
                website,
                document_prefix,
                phone_number,
                owner_profile_type,
                created_at,
                updated_at,
                billing_address,
                mailing_address,
            },
            tz,
        ): (OwnerProfileFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            name,
            contact_name,
            email,
            website,
            document_prefix,
            phone_number,
            owner_profile_type: Self::map_owner_profile_type(&owner_profile_type),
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
        }
    }
}

impl OwnerProfilePrint {
    fn map_owner_profile_type(owner_profile_type: &str) -> String {
        match owner_profile_type {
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
        tenant::owner_profile::model::test_owner_profile_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn print_with_owner_serializes_flat_payload() {
        let payload = PrintWithOwner {
            data: serde_json::json!({"name": "Example"}),
            owner_profile: (test_owner_profile_full_builder().build().unwrap(), *TEST_TZ).into(),
        };
        let serialized = serde_json::to_value(payload).unwrap();
        assert_eq!(serialized["name"], "Example");
        assert!(serialized["owner_profile"].is_object());
        assert!(serialized.get("data").is_none());
    }

    #[test]
    fn test_from_owner_profile_full() {
        let owner_profile_full = test_owner_profile_full_builder().build().unwrap();
        let OwnerProfileFull {
            id,
            name,
            contact_name,
            email,
            website,
            document_prefix,
            phone_number,
            owner_profile_type,
            ..
        } = owner_profile_full.clone();
        let owner_profile_resolved_print = OwnerProfilePrint::from((owner_profile_full, *TEST_TZ));
        let owner_profile_resolved_print_expected = OwnerProfilePrint {
            id,
            name,
            contact_name,
            email,
            website,
            document_prefix,
            phone_number,
            owner_profile_type: OwnerProfilePrint::map_owner_profile_type(&owner_profile_type),
            billing_address: None,
            mailing_address: None,
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
        };

        assert_eq!(
            owner_profile_resolved_print,
            owner_profile_resolved_print_expected
        );
    }
}
