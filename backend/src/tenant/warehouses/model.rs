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
pub struct Warehouse {
    pub id: Uuid,
    pub name: String,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub status: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct WarehouseFull {
    pub id: Uuid,
    pub name: String,
    pub contact_name: Option<String>,
    pub contact_phone: Option<String>,
    pub status: String,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<(Warehouse, User)> for WarehouseFull {
    fn from((warehouse, created_by): (Warehouse, User)) -> Self {
        Self {
            id: warehouse.id,
            name: warehouse.name,
            contact_name: warehouse.contact_name,
            contact_phone: warehouse.contact_phone,
            status: warehouse.status,
            created_by,
            created_at: warehouse.created_at,
            updated_at: warehouse.updated_at,
            deleted_at: warehouse.deleted_at,
        }
    }
}

pub fn test_warehouse_full_builder() -> WarehouseFullBuilder {
    let mut builder = WarehouseFullBuilder::default();

    builder
        .id(Uuid::now_v7())
        .name("Test warehouse".to_string())
        .contact_name(Some("Test Contact".to_string()))
        .contact_phone(Some("+36301234567".to_string()))
        .status("active".to_string())
        .created_by(test_user_builder().build().unwrap())
        .created_at(*TEST_TIME)
        .updated_at(*TEST_TIME)
        .deleted_at(None);

    builder
}
