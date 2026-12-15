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

use crate::common::CommonBuilderError;
use chrono::{DateTime, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    common::TEST_TIME,
    tenant::users::model::{User, test_user_builder},
};

#[derive(Debug, Clone, Serialize, Deserialize, Builder, FromRow, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub unit_of_measure_id: Uuid,
    pub status: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct ProductFull {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub unit_of_measure: UnitOfMeasure,
    pub status: String,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<(Product, UnitOfMeasure, User)> for ProductFull {
    fn from((product, unit_of_measure, created_by): (Product, UnitOfMeasure, User)) -> Self {
        Self {
            id: product.id,
            name: product.name,
            description: product.description,
            unit_of_measure,
            status: product.status,
            created_by,
            created_at: product.created_at,
            updated_at: product.updated_at,
            deleted_at: product.deleted_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
pub struct UnitOfMeasure {
    pub id: Uuid,
    pub unit_of_measure: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

pub fn test_unit_of_measure_builder() -> UnitOfMeasureBuilder {
    let mut builder = UnitOfMeasureBuilder::default();

    builder
        .id(Uuid::now_v7())
        .unit_of_measure("db".to_string())
        .created_by_id(Uuid::now_v7())
        .created_at(*TEST_TIME)
        .deleted_at(None);

    builder
}

pub fn test_product_full_builder() -> ProductFullBuilder {
    let mut builder = ProductFullBuilder::default();

    builder
        .id(Uuid::now_v7())
        .name("Test product".to_string())
        .description(Some("Test description".to_string()))
        .unit_of_measure(test_unit_of_measure_builder().build().unwrap())
        .status("active".to_string())
        .created_by(test_user_builder().build().unwrap())
        .created_at(*TEST_TIME)
        .updated_at(*TEST_TIME)
        .deleted_at(None);

    builder
}
