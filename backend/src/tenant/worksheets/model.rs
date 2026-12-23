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
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    common::TEST_TIME,
    tenant::{
        customers::model::{CustomerFull, test_customer_full_builder},
        users::model::{User, test_user_builder},
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct Worksheet {
    pub id: Uuid,
    pub display_id: String,
    pub description: Option<String>,
    pub customer_id: Uuid,
    pub created_by_id: Uuid,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub net_material_cost: BigDecimal,
    pub gross_material_cost: BigDecimal,
    pub net_work_cost: BigDecimal,
    pub gross_work_cost: BigDecimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct WorksheetFull {
    pub id: Uuid,
    pub display_id: String,
    pub description: Option<String>,
    pub customer: CustomerFull,
    pub created_by: User,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub net_material_cost: BigDecimal,
    pub gross_material_cost: BigDecimal,
    pub net_work_cost: BigDecimal,
    pub gross_work_cost: BigDecimal,
}

impl From<(Worksheet, CustomerFull, User)> for WorksheetFull {
    fn from((worksheet, customer, created_by): (Worksheet, CustomerFull, User)) -> Self {
        Self {
            id: worksheet.id,
            display_id: worksheet.display_id,
            description: worksheet.description,
            customer,
            created_by,
            status: worksheet.status,
            created_at: worksheet.created_at,
            updated_at: worksheet.updated_at,
            deleted_at: worksheet.deleted_at,
            net_material_cost: worksheet.net_material_cost,
            gross_material_cost: worksheet.gross_material_cost,
            net_work_cost: worksheet.net_work_cost,
            gross_work_cost: worksheet.gross_work_cost,
        }
    }
}

pub fn test_worksheet_builder() -> WorksheetBuilder {
    let mut builder = WorksheetBuilder::default();
    builder
        .id(Uuid::now_v7())
        .display_id("KD-2026-1".to_string())
        .description(Some("Test description".to_string()))
        .customer_id(Uuid::now_v7())
        .created_by_id(Uuid::now_v7())
        .status("open".to_string())
        .created_at(*TEST_TIME)
        .updated_at(*TEST_TIME)
        .deleted_at(None)
        .net_material_cost("10".parse().unwrap())
        .gross_material_cost("20".parse().unwrap())
        .net_work_cost("30".parse().unwrap())
        .gross_work_cost("40".parse().unwrap());

    builder
}

pub fn test_worksheet_full_builder() -> WorksheetFullBuilder {
    let mut builder = WorksheetFullBuilder::default();
    builder
        .id(Uuid::now_v7())
        .display_id("KD-2026-1".to_string())
        .description(Some("Test description".to_string()))
        .customer(test_customer_full_builder().build().unwrap())
        .created_by(test_user_builder().build().unwrap())
        .status("open".to_string())
        .created_at(*TEST_TIME)
        .updated_at(*TEST_TIME)
        .deleted_at(None)
        .net_material_cost("10".parse().unwrap())
        .gross_material_cost("20".parse().unwrap())
        .net_work_cost("30".parse().unwrap())
        .gross_work_cost("40".parse().unwrap());

    builder
}
