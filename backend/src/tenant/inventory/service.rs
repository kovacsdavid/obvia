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
use crate::tenant::inventory::dto::print::InventoryFullPrint;
use crate::tenant::inventory::dto::user_input::InventoryUserInput;
use crate::tenant::inventory::model::test_inventory_full_builder;
use crate::tenant::inventory::model::{Inventory, InventoryFull};
use crate::tenant::inventory::types::inventory::{InventoryFilterBy, InventoryOrderBy};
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
pub enum InventoryServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,

    #[error("Hiba történt az adatok feldolgozása során: {0}")]
    UnprocessableEntry(&'static str),

    #[error("A lista nem létezik")]
    InvalidSelectList,

    #[error("A megadott termékhez már létezik raktárkészlet ebben a raktárban!")]
    InventoryExists,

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
}

impl From<BaseServiceError> for InventoryServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => InventoryServiceError::Unauthorized,
        }
    }
}

impl From<InventoryServiceError> for AppError {
    fn from(value: InventoryServiceError) -> Self {
        match value {
            InventoryServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            InventoryServiceError::InventoryExists => (
                Level::DEBUG,
                StatusCode::CONFLICT,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            InventoryServiceError::UnprocessableEntry(_) => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            InventoryServiceError::Repository(RepositoryError::Database(
                sqlx::Error::RowNotFound,
            )) => (
                Level::DEBUG,
                StatusCode::NOT_FOUND,
                AppErrorVisibility::UserFacing,
                json!({"message": "Nem található"}),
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

pub type InventoryServiceResult<T> = Result<T, InventoryServiceError>;

pub enum InventorySelectLists {
    Products,
    Currencies,
    Warehouses,
    Taxes,
}

impl FromStr for InventorySelectLists {
    type Err = InventoryServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "products" => Ok(Self::Products),
            "currencies" => Ok(Self::Currencies),
            "warehouses" => Ok(Self::Warehouses),
            "taxes" => Ok(Self::Taxes),
            _ => Err(InventoryServiceError::InvalidSelectList),
        }
    }
}

pub trait InventoryService {
    fn insert(
        &self,
        payload: &InventoryUserInput,
    ) -> impl Future<Output = InventoryServiceResult<Inventory>> + Send;
    fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> impl Future<Output = InventoryServiceResult<Vec<SelectOption>>> + Send;
    fn get_full(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryServiceResult<InventoryFull>> + Send;
    fn get(&self, payload: Uuid) -> impl Future<Output = InventoryServiceResult<Inventory>> + Send;
    fn update(
        &self,
        payload: &InventoryUserInput,
    ) -> impl Future<Output = InventoryServiceResult<Inventory>> + Send;
    fn delete(&self, payload: Uuid) -> impl Future<Output = InventoryServiceResult<()>> + Send;
    fn get_paged(
        &self,
        get_query: &ResourceQuery<InventoryOrderBy, InventoryFilterBy>,
    ) -> impl Future<Output = InventoryServiceResult<(PaginatorMeta, Vec<InventoryFull>)>> + Send;
    fn print(&self, payload: Uuid) -> impl Future<Output = InventoryServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(
        &self,
        path: &Path,
    ) -> impl Future<Output = InventoryServiceResult<()>> + Sync;
}

impl<T> InventoryService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(&self, payload: &InventoryUserInput) -> InventoryServiceResult<Inventory> {
        self.app_state()
            .inventory_repo(
                self.claims()?
                    .active_tenant()
                    .ok_or(InventoryServiceError::Unauthorized)?,
            )?
            .insert(payload, self.claims()?.sub())
            .await
            .map_err(|e| {
                if e.is_unique_violation() {
                    InventoryServiceError::InventoryExists
                } else {
                    e.into()
                }
            })
    }

    async fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> InventoryServiceResult<Vec<SelectOption>> {
        let active_tenant = self
            .claims()?
            .active_tenant()
            .ok_or(InventoryServiceError::Unauthorized)?;
        Ok(match InventorySelectLists::from_str(select_list)? {
            InventorySelectLists::Products => {
                self.app_state()
                    .products_repo(active_tenant)?
                    .get_select_list_items()
                    .await?
            }
            InventorySelectLists::Currencies => {
                self.app_state()
                    .currencies_repo(active_tenant)?
                    .get_all_countries_select_list_items()
                    .await?
            }
            InventorySelectLists::Warehouses => {
                self.app_state()
                    .warehouses_repo(active_tenant)?
                    .get_select_list_items()
                    .await?
            }
            InventorySelectLists::Taxes => {
                self.app_state()
                    .taxes_repo(active_tenant)?
                    .get_select_list_items()
                    .await?
            }
        })
    }
    async fn get_full(&self, payload: Uuid) -> InventoryServiceResult<InventoryFull> {
        Ok(self
            .app_state()
            .inventory_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }
    async fn get(&self, payload: Uuid) -> InventoryServiceResult<Inventory> {
        Ok(self
            .app_state()
            .inventory_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }

    async fn update(&self, payload: &InventoryUserInput) -> InventoryServiceResult<Inventory> {
        if !payload.id.is_present() {
            return Err(InventoryServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }
        Ok(self
            .app_state()
            .inventory_repo(self.active_tenant()?)?
            .update(payload)
            .await?)
    }
    async fn delete(&self, payload: Uuid) -> InventoryServiceResult<()> {
        Ok(self
            .app_state()
            .inventory_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }
    async fn get_paged(
        &self,
        get_query: &ResourceQuery<InventoryOrderBy, InventoryFilterBy>,
    ) -> InventoryServiceResult<(PaginatorMeta, Vec<InventoryFull>)> {
        Ok(self
            .app_state()
            .inventory_repo(
                self.claims()?
                    .active_tenant()
                    .ok_or(InventoryServiceError::Unauthorized)?,
            )?
            .get_paged(get_query)
            .await?)
    }

    async fn print(&self, payload: Uuid) -> InventoryServiceResult<Vec<u8>> {
        let tz = self.claims()?.tz()?;
        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::InventoryView,
            PrintWithOwner {
                data: InventoryFullPrint::from((
                    self.app_state()
                        .inventory_repo(self.active_tenant()?)?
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
    async fn print_snapshot(&self, path: &Path) -> InventoryServiceResult<()> {
        let inventory_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse()?;
        let product_id = "0237354a-21ab-46f4-a4ca-b21cb08561d7".parse()?;
        let warehouse_id = "521f9728-f59f-435d-8656-69ba4273254c".parse()?;
        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::InventoryView,
            PrintWithOwner {
                data: InventoryFullPrint::from((
                    test_inventory_full_builder()
                        .id(inventory_id)
                        .product(test_product_full_builder().id(product_id).build()?)
                        .warehouse(test_warehouse_full_builder().id(warehouse_id).build()?)
                        .build()?,
                    *TEST_TZ,
                )),
                owner_profile: (
                    test_owner_profile_full_builder()
                        .id("de6c4563-640e-483c-ad2d-d47b1c9115b7".parse()?)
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
