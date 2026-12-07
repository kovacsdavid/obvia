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

use crate::tenant::{
    currencies::model::Currency, products::model::UnitOfMeasure, taxes::model::TaxFull,
    users::model::User,
};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, utoipa::ToSchema)]
pub struct Service {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub default_price: Option<BigDecimal>,
    pub default_tax_id: Option<Uuid>,
    pub currency_code: Option<String>,
    pub status: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub unit_of_measure_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
pub struct ServiceFull {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub default_price: Option<BigDecimal>,
    pub default_tax: Option<TaxFull>,
    pub currency: Option<Currency>,
    pub status: String,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub unit_of_measure: UnitOfMeasure,
}

impl
    From<(
        Service,
        Option<TaxFull>,
        Option<Currency>,
        UnitOfMeasure,
        User,
    )> for ServiceFull
{
    fn from(
        (service, default_tax, currency, unit_of_measure, created_by): (
            Service,
            Option<TaxFull>,
            Option<Currency>,
            UnitOfMeasure,
            User,
        ),
    ) -> Self {
        Self {
            id: service.id,
            name: service.name,
            description: service.description,
            default_price: service.default_price,
            default_tax,
            currency,
            status: service.status,
            created_by,
            created_at: service.created_at,
            updated_at: service.updated_at,
            deleted_at: service.deleted_at,
            unit_of_measure,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::{
        common::TEST_TIME,
        tenant::{
            currencies::model::tests::test_currency_builder,
            products::model::tests::test_unit_of_measure_builder,
            users::model::tests::test_user_builder,
        },
    };

    use super::*;

    pub fn test_service_full_builder() -> ServiceFullBuilder {
        let mut builder = ServiceFullBuilder::default();
        builder
            .id(Uuid::now_v7())
            .name("Test service".to_string())
            .description(Some("Test description".to_string()))
            .default_price(None)
            .default_tax(None)
            .default_tax(None)
            .currency(Some(test_currency_builder().build().unwrap()))
            .status("active".to_string())
            .created_by(test_user_builder().build().unwrap())
            .created_at(*TEST_TIME)
            .updated_at(*TEST_TIME)
            .deleted_at(None)
            .unit_of_measure(test_unit_of_measure_builder().build().unwrap());

        builder
    }
}
