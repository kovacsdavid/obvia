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

use crate::tenant::address::model::Country;
use serde::Serialize;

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

#[cfg(test)]
mod tests {
    use crate::tenant::address::model::test_country_builder;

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
}
