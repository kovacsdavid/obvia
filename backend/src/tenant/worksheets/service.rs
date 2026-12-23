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

use crate::common::dto::PaginatorMeta;
use crate::common::error::RepositoryError;
use crate::common::error::v2::{AppError, AppErrorVisibility};
use crate::common::model::SelectOption;
#[double]
use crate::common::pdf::PdfGenerator;
use crate::common::pdf::{PdfGenError, PdfTemplates};
use crate::common::query_parser::ResourceQuery;
use crate::common::service::{BaseService, BaseServiceError};
use crate::common::{AppStateInterface, CommonBuilderError, TEST_TZ};
use crate::manager::auth::dto::claims::ClaimsError;
use crate::tenant::address::model::test_address_full_builder;
use crate::tenant::customers::model::test_customer_full_builder;
use crate::tenant::inventory::model::test_inventory_full_builder;
use crate::tenant::inventory_movements::model::test_inventory_movement_full_builder;
use crate::tenant::owner_profile::model::test_owner_profile_full_builder;
use crate::tenant::products::model::test_product_full_builder;
use crate::tenant::services::model::test_service_full_builder;
use crate::tenant::tasks::model::test_task_full_builder;
use crate::tenant::warehouses::model::test_warehouse_full_builder;
use crate::tenant::worksheets::dto::print::{WorksheetPrint, WorksheetPrintError};
use crate::tenant::worksheets::dto::user_input::WorksheetUserInput;
use crate::tenant::worksheets::model::{Worksheet, WorksheetFull, test_worksheet_full_builder};
use crate::tenant::worksheets::types::worksheet::{WorksheetFilterBy, WorksheetOrderBy};
use axum::http::StatusCode;
use mockall_double::double;
use serde_json::json;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::str::FromStr;
use thiserror::Error;
use tracing::Level;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum WorksheetsServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,

    #[error("Hiba történt az adatok feldolgozása során: {0}")]
    UnprocessableEntry(&'static str),

    #[error("A lista nem létezik")]
    InvalidSelectList,

    #[error("PdfGen error: {0}")]
    PdfGenError(#[from] PdfGenError),

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),

    #[error("Claims error: {0}")]
    ClaimsError(#[from] ClaimsError),

    #[error("InvalidState error: {0}")]
    InvalidState(&'static str),

    #[error("BuilderError: {0}")]
    BuilderError(#[from] CommonBuilderError),

    #[error("UuidError: {0}")]
    UuidError(#[from] uuid::Error),

    #[error("{0}")]
    WorksheetResolvedPrintError(#[from] WorksheetPrintError),
}

impl From<BaseServiceError> for WorksheetsServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => WorksheetsServiceError::Unauthorized,
        }
    }
}

impl From<WorksheetsServiceError> for AppError {
    fn from(value: WorksheetsServiceError) -> Self {
        match value {
            WorksheetsServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            WorksheetsServiceError::UnprocessableEntry(_)
            | WorksheetsServiceError::WorksheetResolvedPrintError(_) => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            WorksheetsServiceError::Repository(RepositoryError::Database(
                sqlx::Error::RowNotFound,
            )) => (
                Level::DEBUG,
                StatusCode::NOT_FOUND,
                AppErrorVisibility::UserFacing,
                json!({"message": "Nem található"}),
            )
                .into(),
            WorksheetsServiceError::Repository(RepositoryError::DocumentPrefixNotSet) => (
                Level::DEBUG,
                StatusCode::CONFLICT,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            _ => (
                Level::ERROR,
                StatusCode::INTERNAL_SERVER_ERROR,
                AppErrorVisibility::Internal,
                json!({"message": value.to_string()}),
            )
                .into(),
        }
    }
}

type WorksheetsServiceResult<T> = Result<T, WorksheetsServiceError>;

pub enum WorksheetsSelectLists {
    Customers,
}

impl FromStr for WorksheetsSelectLists {
    type Err = WorksheetsServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "customers" => Ok(Self::Customers),
            _ => Err(Self::Err::InvalidSelectList),
        }
    }
}

pub trait WorksheetService {
    fn insert(
        &self,
        payload: &WorksheetUserInput,
    ) -> impl Future<Output = WorksheetsServiceResult<Worksheet>> + Send;
    fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> impl Future<Output = WorksheetsServiceResult<Vec<SelectOption>>> + Send;
    fn get_full(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = WorksheetsServiceResult<WorksheetFull>> + Send;
    fn get(&self, payload: Uuid)
    -> impl Future<Output = WorksheetsServiceResult<Worksheet>> + Send;
    fn update(
        &self,
        payload: &WorksheetUserInput,
    ) -> impl Future<Output = WorksheetsServiceResult<Worksheet>> + Send;
    fn delete(&self, payload: Uuid) -> impl Future<Output = WorksheetsServiceResult<()>> + Send;
    fn get_paged(
        &self,
        get_query: &ResourceQuery<WorksheetOrderBy, WorksheetFilterBy>,
    ) -> impl Future<Output = WorksheetsServiceResult<(PaginatorMeta, Vec<WorksheetFull>)>> + Send;
    fn print(&self, payload: Uuid)
    -> impl Future<Output = WorksheetsServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(
        &self,
        path: &Path,
    ) -> impl Future<Output = WorksheetsServiceResult<()>> + Send;
}

impl<T> WorksheetService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(&self, payload: &WorksheetUserInput) -> WorksheetsServiceResult<Worksheet> {
        Ok(self
            .app_state()
            .worksheets_repo(self.active_tenant()?)?
            .insert(payload, self.claims()?.sub())
            .await?)
    }

    async fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> WorksheetsServiceResult<Vec<SelectOption>> {
        Ok(match WorksheetsSelectLists::from_str(select_list)? {
            WorksheetsSelectLists::Customers => {
                self.app_state()
                    .customers_repo(self.active_tenant()?)?
                    .get_select_list_items()
                    .await?
            }
        })
    }
    async fn get_full(&self, payload: Uuid) -> WorksheetsServiceResult<WorksheetFull> {
        Ok(self
            .app_state()
            .worksheets_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }

    async fn get(&self, payload: Uuid) -> WorksheetsServiceResult<Worksheet> {
        Ok(self
            .app_state()
            .worksheets_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }

    async fn update(&self, payload: &WorksheetUserInput) -> WorksheetsServiceResult<Worksheet> {
        if !payload.id.is_present() {
            return Err(WorksheetsServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }
        Ok(self
            .app_state()
            .worksheets_repo(self.active_tenant()?)?
            .update(payload)
            .await?)
    }
    async fn delete(&self, payload: Uuid) -> WorksheetsServiceResult<()> {
        Ok(self
            .app_state()
            .worksheets_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }

    async fn get_paged(
        &self,
        get_query: &ResourceQuery<WorksheetOrderBy, WorksheetFilterBy>,
    ) -> WorksheetsServiceResult<(PaginatorMeta, Vec<WorksheetFull>)> {
        Ok(self
            .app_state()
            .worksheets_repo(self.active_tenant()?)?
            .get_paged(get_query)
            .await?)
    }

    async fn print(&self, payload: Uuid) -> WorksheetsServiceResult<Vec<u8>> {
        let worksheet = self
            .app_state()
            .worksheets_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?;
        let owner_profile = self
            .app_state()
            .owner_profile_repo(self.active_tenant()?)?
            .get_full()
            .await?;
        let tasks = self
            .app_state()
            .tasks_repo(self.active_tenant()?)?
            .get_full_by_worksheet_id(payload)
            .await?;
        let materials = self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .get_full_vec_by_worksheet_id(payload)
            .await?;

        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::WorksheetView,
            WorksheetPrint::try_from((
                worksheet,
                tasks,
                materials,
                owner_profile,
                self.claims()?.tz()?,
            ))?,
        )?)
    }

    async fn print_snapshot(&self, path: &Path) -> WorksheetsServiceResult<()> {
        // NOTE: Values here must match the values in the tests!
        let worksheet_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse()?;
        let customer_id = "de6c4563-640e-483c-ad2d-d47b1c9115b7".parse()?;

        let mut tasks = vec![];

        for task_nr in 1..=3 {
            tasks.push(
                test_task_full_builder()
                    .service(
                        test_service_full_builder()
                            .name(format!("Test task {task_nr}"))
                            .build()?,
                    )
                    .build()?,
            );
        }

        let mut materials = vec![];

        for material_nr in 1..=2 {
            materials.push(
                test_inventory_movement_full_builder()
                    .inventory(
                        test_inventory_full_builder()
                            .product(
                                test_product_full_builder()
                                    .name(format!("Test material {material_nr}"))
                                    .build()?,
                            )
                            .warehouse(test_warehouse_full_builder().build()?)
                            .build()?,
                    )
                    .build()?,
            );
        }

        let owner_profile = test_owner_profile_full_builder()
            .billing_address(Some(test_address_full_builder().build()?))
            .build()?;

        let worksheet = test_worksheet_full_builder()
            .customer(
                test_customer_full_builder()
                    .id(customer_id)
                    .build()
                    .unwrap(),
            )
            .id(worksheet_id)
            .build()?;

        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::WorksheetView,
            WorksheetPrint::try_from((worksheet, tasks, materials, owner_profile, *TEST_TZ))?,
        )?;

        let mut file = File::create(path)?;
        file.write_all(&pdf)?;
        Ok(())
    }
}
