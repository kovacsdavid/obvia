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

use crate::{
    common::CommonBuilderError,
    tenant::{
        currencies::model::Currency, services::model::ServiceFull, taxes::model::TaxFull,
        users::model::User, worksheets::model::WorksheetFull,
    },
};
use bigdecimal::BigDecimal;
use chrono::{DateTime, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct Task {
    pub id: Uuid,
    pub worksheet_id: Uuid,
    pub service_id: Uuid,
    pub currency_code: String,
    pub quantity: Option<BigDecimal>,
    pub price: Option<BigDecimal>,
    pub tax_id: Uuid,
    pub created_by_id: Uuid,
    pub status: String,
    pub priority: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct TaskFull {
    pub id: Uuid,
    pub worksheet: WorksheetFull,
    pub service: ServiceFull,
    pub currency: Currency,
    pub quantity: Option<BigDecimal>,
    pub price: Option<BigDecimal>,
    pub tax: TaxFull,
    pub created_by: User,
    pub status: String,
    pub priority: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub description: Option<String>,
}

impl From<(Task, WorksheetFull, ServiceFull, Currency, TaxFull, User)> for TaskFull {
    fn from(
        (task, worksheet, service, currency, tax, created_by): (
            Task,
            WorksheetFull,
            ServiceFull,
            Currency,
            TaxFull,
            User,
        ),
    ) -> Self {
        Self {
            id: task.id,
            worksheet,
            service,
            currency,
            quantity: task.quantity,
            price: task.price,
            tax,
            created_by,
            status: task.status,
            priority: task.priority,
            due_date: task.due_date,
            created_at: task.created_at,
            updated_at: task.updated_at,
            deleted_at: task.deleted_at,
            description: task.description,
        }
    }
}

#[cfg(test)]
pub mod tests {
    use crate::{
        common::TEST_TIME,
        tenant::{
            currencies::model::tests::test_currency_builder,
            services::model::tests::test_service_full_builder,
            taxes::model::tests::test_tax_full_builder, users::model::tests::test_user_builder,
            worksheets::model::tests::test_worksheet_full_builder,
        },
    };

    use super::*;

    pub fn test_task_full_builder() -> TaskFullBuilder {
        let mut builder = TaskFullBuilder::default();
        builder
            .id(Uuid::now_v7())
            .worksheet(test_worksheet_full_builder().build().unwrap())
            .service(test_service_full_builder().build().unwrap())
            .currency(test_currency_builder().build().unwrap())
            .quantity(Some("10".parse().unwrap()))
            .price(Some("1000".parse().unwrap()))
            .tax(test_tax_full_builder().build().unwrap())
            .created_by(test_user_builder().build().unwrap())
            .status("in_progress".to_string())
            .priority(Some("normal".to_string()))
            .due_date(Some(*TEST_TIME))
            .created_at(*TEST_TIME)
            .updated_at(*TEST_TIME)
            .deleted_at(None)
            .description(Some("Test description".to_string()));

        builder
    }
}
