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

use crate::common::AppStateInterface;
use crate::common::CommonBuilderError;
use crate::common::TEST_TZ;
use crate::common::dto::PaginatorMeta;
use crate::common::error::RepositoryError;
use crate::common::error::v2::AppError;
use crate::common::error::v2::AppErrorVisibility;
use crate::common::model::SelectOption;
#[double]
use crate::common::pdf::PdfGenerator;
use crate::common::pdf::{PdfGenError, PdfTemplates};
use crate::common::query_parser::ResourceQuery;
use crate::common::service::{BaseService, BaseServiceError};
use crate::manager::auth::dto::claims::ClaimsError;
use crate::tenant::inventory::model::test_inventory_full_builder;
use crate::tenant::inventory_movements::dto::print::InventoryMovementPrint;
use crate::tenant::inventory_movements::dto::user_input::InventoryMovementUserInput;
use crate::tenant::inventory_movements::model::test_inventory_movement_full_builder;
use crate::tenant::inventory_movements::model::{InventoryMovement, InventoryMovementFull};
use crate::tenant::inventory_movements::types::{
    InventoryMovementFilterBy, InventoryMovementOrderBy,
};
use crate::tenant::owner_profile::dto::print::PrintWithOwner;
use crate::tenant::owner_profile::model::test_owner_profile_full_builder;
use crate::tenant::products::model::test_product_full_builder;
use crate::tenant::warehouses::model::test_warehouse_full_builder;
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
pub enum InventoryMovementsServiceError {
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

    #[error("BuilderError: {0}")]
    BuilderError(#[from] CommonBuilderError),

    #[error("UuidError: {0}")]
    UuidError(#[from] uuid::Error),

    #[error("Nem áll rendelkezésre elegendő készlet a művelet végrehajtásához")]
    OutOfStock,
}

impl From<BaseServiceError> for InventoryMovementsServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => InventoryMovementsServiceError::Unauthorized,
        }
    }
}

impl From<InventoryMovementsServiceError> for AppError {
    fn from(value: InventoryMovementsServiceError) -> Self {
        match value {
            InventoryMovementsServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            InventoryMovementsServiceError::UnprocessableEntry(_) => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            InventoryMovementsServiceError::Repository(RepositoryError::Database(
                sqlx::Error::RowNotFound,
            )) => (
                Level::DEBUG,
                StatusCode::NOT_FOUND,
                AppErrorVisibility::UserFacing,
                json!({"message": "Nem található"}),
            )
                .into(),
            InventoryMovementsServiceError::OutOfStock => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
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

pub type InventoryMovementsServiceResult<T> = Result<T, InventoryMovementsServiceError>;

pub enum InventoryMovementsSelectLists {
    Worksheets,
    Taxes,
    Inventory,
}

impl FromStr for InventoryMovementsSelectLists {
    type Err = InventoryMovementsServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "worksheets" => Ok(Self::Worksheets),
            "taxes" => Ok(Self::Taxes),
            "inventory" => Ok(Self::Inventory),
            _ => Err(InventoryMovementsServiceError::InvalidSelectList),
        }
    }
}

pub trait InventoryMovementService {
    fn insert(
        &self,
        payload: &InventoryMovementUserInput,
    ) -> impl Future<Output = InventoryMovementsServiceResult<InventoryMovement>> + Send;
    fn update(
        &self,
        payload: &InventoryMovementUserInput,
    ) -> impl Future<Output = InventoryMovementsServiceResult<InventoryMovement>> + Send;
    fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> impl Future<Output = InventoryMovementsServiceResult<Vec<SelectOption>>> + Send;
    fn get_full(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryMovementsServiceResult<InventoryMovementFull>> + Send;
    fn get(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryMovementsServiceResult<InventoryMovement>> + Send;
    fn delete(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryMovementsServiceResult<()>> + Send;
    fn get_paged_by_inventory_id(
        &self,
        get_query: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        inventory_id: Uuid,
    ) -> impl Future<
        Output = InventoryMovementsServiceResult<(PaginatorMeta, Vec<InventoryMovementFull>)>,
    > + Send;
    fn get_paged_by_worksheet_id(
        &self,
        get_query: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        worksheet_id: Uuid,
    ) -> impl Future<
        Output = InventoryMovementsServiceResult<(PaginatorMeta, Vec<InventoryMovementFull>)>,
    > + Send;
    fn print(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryMovementsServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(
        &self,
        path: &Path,
    ) -> impl Future<Output = InventoryMovementsServiceResult<()>> + Sync;
}

impl<T> InventoryMovementService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(
        &self,
        payload: &InventoryMovementUserInput,
    ) -> InventoryMovementsServiceResult<InventoryMovement> {
        match self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .insert(payload, self.claims()?.sub())
            .await
        {
            Ok(result) => Ok(result),
            Err(e) => match &e {
                RepositoryError::Database(dbe) => {
                    if dbe
                        .to_string()
                        .contains("Inventory quantity cannot be negative.")
                    {
                        Err(InventoryMovementsServiceError::OutOfStock)
                    } else {
                        Err(e.into())
                    }
                }
                _ => Err(e.into()),
            },
        }
    }
    async fn get(&self, payload: Uuid) -> InventoryMovementsServiceResult<InventoryMovement> {
        Ok(self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }
    async fn update(
        &self,
        payload: &InventoryMovementUserInput,
    ) -> InventoryMovementsServiceResult<InventoryMovement> {
        if !payload.id.is_present() {
            return Err(InventoryMovementsServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }

        match self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .update(payload)
            .await
        {
            Ok(result) => Ok(result),
            Err(e) => match &e {
                RepositoryError::Database(dbe) => {
                    if dbe
                        .to_string()
                        .contains("Inventory quantity cannot be negative.")
                    {
                        Err(InventoryMovementsServiceError::OutOfStock)
                    } else {
                        Err(e.into())
                    }
                }
                _ => Err(e.into()),
            },
        }
    }
    async fn get_full(
        &self,
        payload: Uuid,
    ) -> InventoryMovementsServiceResult<InventoryMovementFull> {
        Ok(self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }

    async fn delete(&self, payload: Uuid) -> InventoryMovementsServiceResult<()> {
        match self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await
        {
            Ok(result) => Ok(result),
            Err(e) => match &e {
                RepositoryError::Database(dbe) => {
                    if dbe
                        .to_string()
                        .contains("Inventory quantity cannot be negative.")
                    {
                        Err(InventoryMovementsServiceError::OutOfStock)
                    } else {
                        Err(e.into())
                    }
                }
                _ => Err(e.into()),
            },
        }
    }

    async fn get_paged_by_inventory_id(
        &self,
        get_query: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        inventory_id: Uuid,
    ) -> InventoryMovementsServiceResult<(PaginatorMeta, Vec<InventoryMovementFull>)> {
        Ok(self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .get_paged_by_inventory_id(get_query, inventory_id)
            .await?)
    }
    async fn get_paged_by_worksheet_id(
        &self,
        get_query: &ResourceQuery<InventoryMovementOrderBy, InventoryMovementFilterBy>,
        worksheet_id: Uuid,
    ) -> InventoryMovementsServiceResult<(PaginatorMeta, Vec<InventoryMovementFull>)> {
        Ok(self
            .app_state()
            .inventory_movements_repo(self.active_tenant()?)?
            .get_paged_by_worksheet_id(get_query, worksheet_id)
            .await?)
    }
    async fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> InventoryMovementsServiceResult<Vec<SelectOption>> {
        let active_tenant = self.active_tenant()?;
        Ok(
            match InventoryMovementsSelectLists::from_str(select_list)? {
                InventoryMovementsSelectLists::Worksheets => {
                    self.app_state()
                        .worksheets_repo(active_tenant)?
                        .get_select_list_items()
                        .await?
                }
                InventoryMovementsSelectLists::Taxes => {
                    self.app_state()
                        .taxes_repo(active_tenant)?
                        .get_select_list_items()
                        .await?
                }
                InventoryMovementsSelectLists::Inventory => {
                    self.app_state()
                        .inventory_repo(active_tenant)?
                        .get_select_list_items()
                        .await?
                }
            },
        )
    }

    async fn print(&self, payload: Uuid) -> InventoryMovementsServiceResult<Vec<u8>> {
        let tz = self.claims()?.tz()?;
        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::InventoryMovementView,
            PrintWithOwner {
                data: InventoryMovementPrint::from((
                    self.app_state()
                        .inventory_movements_repo(self.active_tenant()?)?
                        .get_full(payload)
                        .await?,
                    tz,
                )),
                owner_profile: (
                    self.app_state()
                        .owner_profile_repo(self.active_tenant()?)?
                        .get_full()
                        .await?,
                    tz,
                )
                    .into(),
            },
        )?)
    }
    async fn print_snapshot(&self, path: &Path) -> InventoryMovementsServiceResult<()> {
        // NOTE: Values here must match the values in the tests!
        let inventory_movement_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse()?;
        let inventory_id = "ac55ca9c-2cd1-4cdf-8b44-ed4df798c750".parse()?;
        let reference_id = "fd48ade1-a817-431b-8ada-6faea8c9f9dd".parse()?;

        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::InventoryMovementView,
            PrintWithOwner {
                data: InventoryMovementPrint::from((
                    test_inventory_movement_full_builder()
                        .id(inventory_movement_id)
                        .reference_id(Some(reference_id))
                        .inventory(
                            test_inventory_full_builder()
                                .id(inventory_id)
                                .product(test_product_full_builder().build()?)
                                .warehouse(test_warehouse_full_builder().build()?)
                                .build()?,
                        )
                        .build()?,
                    *TEST_TZ,
                )),
                owner_profile: (
                    test_owner_profile_full_builder()
                        .id(Uuid::from_u128(0xde6c4563640e483cad2dd47b1c9115b7))
                        .build()?,
                    *TEST_TZ,
                )
                    .into(),
            },
        )?;
        let mut file = File::create(path)?;
        file.write_all(&pdf)?;
        Ok(())
    }
}
