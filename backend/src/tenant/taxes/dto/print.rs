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
    pub country: CountryPrint, // TODO
    pub tax_category: String,
    pub is_rate_applicable: bool,
    pub legal_text: Option<String>,
    pub reporting_code: Option<String>,
    pub is_default: bool,
    pub status: String,
    pub created_by: UserPrint, // TODO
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
        common::TEST_TZ,
        tenant::{address::model::test_country_builder, users::model::tests::test_user_builder},
    };

    use super::*;
    use chrono::{DateTime, Utc};
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_tax_full() {
        let tax_id = Uuid::now_v7();
        let input_date: DateTime<Utc> = "2026-01-01T01:00:00Z".parse().unwrap();
        let tz: Tz = "Europe/Budapest".parse().unwrap();
        let output_date = "2026. 01. 01. 02:00:00 (Europe/Budapest)".to_string();
        let tax_full = TaxFull {
            id: tax_id,
            rate: Some("10".parse().unwrap()),
            description: "Test tax".to_string(),
            country: test_country_builder().build().unwrap(),
            tax_category: "AK".to_string(),
            is_rate_applicable: true,
            legal_text: None,
            reporting_code: None,
            is_default: true,
            status: "active".to_string(),
            created_by: test_user_builder().build().unwrap(),
            created_at: input_date,
            updated_at: input_date,
            deleted_at: None,
        };
        let tax_full_print = TaxPrint::from((tax_full, tz));
        let tax_full_print_expected = TaxPrint {
            id: tax_id,
            rate: Some("10".parse().unwrap()),
            description: "Test tax".to_string(),
            country: CountryPrint::from(test_country_builder().build().unwrap()),
            tax_category: "Általános adókulcs (AK)".to_string(),
            is_rate_applicable: true,
            legal_text: None,
            reporting_code: None,
            is_default: true,
            status: "Aktív".to_string(),
            created_by: UserPrint::from((test_user_builder().build().unwrap(), *TEST_TZ)),
            created_at: output_date.clone(),
            updated_at: output_date,
            deleted_at: None,
        };

        assert_eq!(tax_full_print, tax_full_print_expected);
    }
}
