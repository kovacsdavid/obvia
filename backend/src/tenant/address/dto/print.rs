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

use crate::tenant::address::model::{AddressFull, Country};
use chrono_tz::Tz;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug)]
pub struct CountryPrint {
    pub code: String,
    pub name: String,
    pub display: String,
}

impl From<Country> for CountryPrint {
    fn from(Country { code, name }: Country) -> Self {
        let display = format!("{code} {name}");
        Self {
            code,
            name,
            display,
        }
    }
}

#[derive(Clone, Serialize, PartialEq, Debug)]
pub struct AddressPrint {
    id: Uuid,
    pub address_type: String,
    pub country: CountryPrint,
    pub postal_code: String,
    pub settlement: String,
    pub mailbox: Option<String>,
    pub topographic_number: Option<String>,
    pub name_of_public_space: Option<String>,
    pub type_of_public_space: Option<String>,
    pub house_number: Option<String>,
    pub building: Option<String>,
    pub stairway: Option<String>,
    pub floor: Option<String>,
    pub door: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub display: String,
}

impl From<(AddressFull, Tz)> for AddressPrint {
    fn from((address, tz): (AddressFull, Tz)) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        let display = address.to_string();
        let AddressFull {
            id,
            address_type,
            country,
            postal_code,
            settlement,
            mailbox,
            topographic_number,
            name_of_public_space,
            type_of_public_space,
            house_number,
            building,
            stairway,
            floor,
            door,
            created_at,
            updated_at,
            deleted_at,
            ..
        } = address;

        Self {
            id,
            address_type,
            country: CountryPrint::from(country),
            postal_code,
            settlement,
            mailbox,
            topographic_number,
            name_of_public_space,
            type_of_public_space,
            house_number,
            building,
            stairway,
            floor,
            door,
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
            display,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::address::model::{test_address_full_builder, test_country_builder},
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_country() {
        let country_print = CountryPrint::from(test_country_builder().build().unwrap());
        let country_print_expected = CountryPrint {
            code: "HU".to_string(),
            name: "Magyarország".to_string(),
            display: "HU Magyarország".to_string(),
        };

        assert_eq!(country_print, country_print_expected);
    }

    #[test]
    fn test_from_address_full() {
        let address_full = test_address_full_builder().build().unwrap();
        let AddressFull {
            id,
            address_type,
            country,
            postal_code,
            settlement,
            mailbox,
            topographic_number,
            name_of_public_space,
            type_of_public_space,
            house_number,
            building,
            stairway,
            floor,
            door,
            ..
        } = address_full.clone();
        let address_print =
            AddressPrint::from((test_address_full_builder().build().unwrap(), *TEST_TZ));
        let address_print_expected = AddressPrint {
            id,
            address_type,
            country: CountryPrint::from(country),
            postal_code,
            settlement,
            mailbox,
            topographic_number,
            name_of_public_space,
            type_of_public_space,
            house_number,
            building,
            stairway,
            floor,
            door,
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
            display: address_full.to_string(),
        };

        assert_eq!(address_print, address_print_expected);
    }
}
