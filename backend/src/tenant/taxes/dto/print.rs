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

use bigdecimal::BigDecimal;
use chrono_tz::Tz;
use serde::Serialize;
use uuid::Uuid;

use crate::tenant::address::dto::print::CountryPrint;
use crate::tenant::taxes::model::TaxFull;
use crate::tenant::users::dto::print::UserPrint;

#[derive(Clone, Serialize, PartialEq, Debug)]
pub struct TaxPrint {
    pub id: Uuid,
    pub rate: Option<BigDecimal>,
    pub description: String,
    pub country: CountryPrint,
    pub tax_category: String,
    pub is_rate_applicable: bool,
    pub legal_text: Option<String>,
    pub reporting_code: Option<String>,
    pub is_default: bool,
    pub status: String,
    pub created_by: UserPrint,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<(TaxFull, Tz)> for TaxPrint {
    fn from(
        (
            TaxFull {
                id,
                rate,
                description,
                country,
                tax_category,
                is_rate_applicable,
                legal_text,
                reporting_code,
                is_default,
                status,
                created_by,
                created_at,
                updated_at,
                deleted_at,
            },
            tz,
        ): (TaxFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            rate,
            description,
            country: (country).into(),
            tax_category: Self::map_tax_category(&tax_category),
            is_rate_applicable,
            legal_text,
            reporting_code,
            is_default,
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

impl TaxPrint {
    fn map_status(status: &str) -> String {
        match status {
            "active" => "Aktív",
            "draft" => "Vázlat",
            "inactive" => "Inaktív",
            _ => "Ismeretlen státusz",
        }
        .to_string()
    }
    fn map_tax_category(tax_category: &str) -> String {
        match tax_category {
            // Adóköteles ügyletek
            "AK" => "Általános adókulcs (AK)",
            // Adómentes ügyletek
            "AAM" => "Alanyi adómentes (AAM)",
            "TAM" => "Tárgyi adómentes (TAM)",
            "KBAET" => "Közösségen belüli adómentes termékértékesítés (KBAET)",
            "KBAUK" => "Új közlekedési eszköz Közösségen belüli értékesítése (KBAUK)",
            "EAM" => "Termékexport (EAM)",
            "NAM" => "Nemzetközi ügyletekhez kapcsolódó mentesség (NAM)",
            // Áfa tárgyi hatályán kívül / külföldön teljesített
            "ATK" => "Áfa tárgyi hatályán kívül (ATK)",
            "EUFAD37" => "Másik tagállamban teljesített, 37. § (1) szerinti szolgáltatás (EUFAD37)",
            "EUFADE" => "Másik tagállamban teljesített, egyéb fordítottan adózó ügylet (EUFADE)",
            "EUE" => "Másik tagállamban teljesített, nem fordítottan adózó ügylet (EUE)",
            "HO" => "Harmadik országban teljesített ügylet (HO)",
            // Ingyenes, de ellenérték fejében végzettnek minősülő ügylet
            "REFUNDABLE_VAT" => {
                "Ingyenes ügylet – az áfát a kedvezményezett megtéríti (REFUNDABLE_VAT)"
            }
            "NONREFUNDABLE_VAT" => {
                "Ingyenes ügylet – az áfát a kedvezményezett nem téríti meg (NONREFUNDABLE_VAT)"
            }
            _ => "Ismeretlen adó kategória",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::taxes::model::test_tax_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_tax_full() {
        let tax = test_tax_full_builder().build().unwrap();
        let TaxFull {
            id,
            rate,
            description,
            country,
            tax_category,
            is_rate_applicable,
            legal_text,
            reporting_code,
            is_default,
            status,
            created_by,
            ..
        } = tax.clone();
        let print = TaxPrint::from((tax, *TEST_TZ));
        let print_expected = TaxPrint {
            id,
            rate,
            description,
            country: (country).into(),
            tax_category: TaxPrint::map_tax_category(&tax_category),
            is_rate_applicable,
            legal_text,
            reporting_code,
            is_default,
            status: TaxPrint::map_status(&status),
            created_by: (created_by, *TEST_TZ).into(),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
        };

        assert_eq!(print, print_expected);
    }
}
