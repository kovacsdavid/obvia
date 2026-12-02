/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2025 Kovács Dávid <kapcsolat@kovacsdavid.dev>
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
use chrono::{DateTime, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::tenant::{address::model::Country, users::model::User};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
pub struct Tax {
    pub id: Uuid,
    pub rate: Option<BigDecimal>,
    pub description: String,
    pub country_code: String,
    pub tax_category: String,
    pub is_rate_applicable: bool,
    pub legal_text: Option<String>,
    pub reporting_code: Option<String>,
    pub is_default: bool,
    pub status: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
pub struct TaxFull {
    pub id: Uuid,
    pub rate: Option<BigDecimal>,
    pub description: String,
    pub country: Country,
    pub tax_category: String,
    pub is_rate_applicable: bool,
    pub legal_text: Option<String>,
    pub reporting_code: Option<String>,
    pub is_default: bool,
    pub status: String,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<(Tax, Country, User)> for TaxFull {
    fn from((tax, country, created_by): (Tax, Country, User)) -> Self {
        Self {
            id: tax.id,
            rate: tax.rate,
            description: tax.description,
            country,
            tax_category: tax.tax_category,
            is_rate_applicable: tax.is_rate_applicable,
            legal_text: tax.legal_text,
            reporting_code: tax.reporting_code,
            is_default: tax.is_default,
            status: tax.status,
            created_by,
            created_at: tax.created_at,
            updated_at: tax.updated_at,
            deleted_at: tax.deleted_at,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::tenant::{
        address::model::test_country_builder, users::model::tests::test_user_builder,
    };

    use super::*;

    pub fn test_tax_full_builder() -> TaxFullBuilder {
        let mut builder = TaxFullBuilder::default();

        builder
            .id(Uuid::now_v7())
            .rate(Some("27".parse().unwrap()))
            .description("ÁFA".to_string())
            .country(test_country_builder().build().unwrap())
            .tax_category("AK".to_string())
            .is_rate_applicable(true)
            .legal_text(Some("Some legal text".to_string()))
            .reporting_code(None)
            .is_default(false)
            .status("active".to_string())
            .created_by(test_user_builder().build().unwrap())
            .created_at(*TEST_TIME)
            .updated_at(*TEST_TIME)
            .deleted_at(None);

        builder
    }
}
