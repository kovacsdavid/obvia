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
use crate::tenant::inventory::model::test_inventory_full_builder;
use crate::tenant::inventory_reservations::dto::print::InventoryReservationPrint;
use crate::tenant::inventory_reservations::dto::user_input::InventoryReservationUserInput;
use crate::tenant::inventory_reservations::model::{
    InventoryReservation, InventoryReservationFull, test_inventory_reservation_full_builder,
};
use crate::tenant::inventory_reservations::types::{
    InventoryReservationFilterBy, InventoryReservationOrderBy,
};
use crate::tenant::owner_profile::dto::print::PrintWithOwner;
use crate::tenant::owner_profile::model::test_owner_profile_full_builder;
use crate::tenant::users::model::test_user_builder;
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
pub enum InventoryReservationsServiceError {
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
}

impl From<BaseServiceError> for InventoryReservationsServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => InventoryReservationsServiceError::Unauthorized,
        }
    }
}

impl From<InventoryReservationsServiceError> for AppError {
    fn from(value: InventoryReservationsServiceError) -> Self {
        match value {
            InventoryReservationsServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            InventoryReservationsServiceError::UnprocessableEntry(_) => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            InventoryReservationsServiceError::Repository(RepositoryError::Database(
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

pub type InventoryReservationsServiceResult<T> = Result<T, InventoryReservationsServiceError>;

pub enum InventoryReservationsSelectLists {
    Worksheets,
    Inventory,
}

impl FromStr for InventoryReservationsSelectLists {
    type Err = InventoryReservationsServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "worksheets" => Ok(Self::Worksheets),
            "inventory" => Ok(Self::Inventory),
            _ => Err(InventoryReservationsServiceError::InvalidSelectList),
        }
    }
}

pub trait InventoryReservationService {
    fn insert(
        &self,
        payload: &InventoryReservationUserInput,
    ) -> impl Future<Output = InventoryReservationsServiceResult<InventoryReservation>> + Send;
    fn update(
        &self,
        payload: &InventoryReservationUserInput,
    ) -> impl Future<Output = InventoryReservationsServiceResult<InventoryReservation>> + Send;
    fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> impl Future<Output = InventoryReservationsServiceResult<Vec<SelectOption>>> + Send;
    fn get_full(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryReservationsServiceResult<InventoryReservationFull>> + Send;
    fn get(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryReservationsServiceResult<InventoryReservation>> + Send;
    fn delete(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryReservationsServiceResult<()>> + Send;
    fn get_paged(
        &self,
        get_query: &ResourceQuery<InventoryReservationOrderBy, InventoryReservationFilterBy>,
        inventory_id: Uuid,
    ) -> impl Future<
        Output = InventoryReservationsServiceResult<(PaginatorMeta, Vec<InventoryReservationFull>)>,
    > + Send;
    fn print(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = InventoryReservationsServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(
        &self,
        path: &Path,
    ) -> impl Future<Output = InventoryReservationsServiceResult<()>> + Sync;
}

impl<T> InventoryReservationService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(
        &self,
        payload: &InventoryReservationUserInput,
    ) -> InventoryReservationsServiceResult<InventoryReservation> {
        Ok(self
            .app_state()
            .inventory_reservations_repo(self.active_tenant()?)?
            .insert(payload.clone(), self.claims()?.sub())
            .await?)
    }
    async fn update(
        &self,
        payload: &InventoryReservationUserInput,
    ) -> InventoryReservationsServiceResult<InventoryReservation> {
        if !payload.id.is_present() {
            return Err(InventoryReservationsServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }
        Ok(self
            .app_state()
            .inventory_reservations_repo(self.active_tenant()?)?
            .update(payload)
            .await?)
    }
    async fn get(&self, payload: Uuid) -> InventoryReservationsServiceResult<InventoryReservation> {
        Ok(self
            .app_state()
            .inventory_reservations_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }

    async fn get_full(
        &self,
        payload: Uuid,
    ) -> InventoryReservationsServiceResult<InventoryReservationFull> {
        Ok(self
            .app_state()
            .inventory_reservations_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }

    async fn delete(&self, payload: Uuid) -> InventoryReservationsServiceResult<()> {
        Ok(self
            .app_state()
            .inventory_reservations_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }

    async fn get_paged(
        &self,
        get_query: &ResourceQuery<InventoryReservationOrderBy, InventoryReservationFilterBy>,
        inventory_id: Uuid,
    ) -> InventoryReservationsServiceResult<(PaginatorMeta, Vec<InventoryReservationFull>)> {
        Ok(self
            .app_state()
            .inventory_reservations_repo(self.active_tenant()?)?
            .get_paged(get_query, inventory_id)
            .await?)
    }

    async fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> InventoryReservationsServiceResult<Vec<SelectOption>> {
        let active_tenant = self
            .claims()?
            .active_tenant()
            .ok_or(InventoryReservationsServiceError::Unauthorized)?;
        Ok(
            match InventoryReservationsSelectLists::from_str(select_list)? {
                InventoryReservationsSelectLists::Worksheets => {
                    self.app_state()
                        .worksheets_repo(active_tenant)?
                        .get_select_list_items()
                        .await?
                }
                InventoryReservationsSelectLists::Inventory => {
                    self.app_state()
                        .inventory_repo(active_tenant)?
                        .get_select_list_items()
                        .await?
                }
            },
        )
    }

    async fn print(&self, payload: Uuid) -> InventoryReservationsServiceResult<Vec<u8>> {
        let tz = self.claims()?.tz()?;
        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::InventoryReservationView,
            PrintWithOwner {
                data: InventoryReservationPrint::from((
                    self.app_state()
                        .inventory_reservations_repo(self.active_tenant()?)?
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
    async fn print_snapshot(&self, path: &Path) -> InventoryReservationsServiceResult<()> {
        // NOTE: Values here must match the values in the tests!
        let inventory_reservation_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse()?;
        let inventory_id = "01a2927d-0d84-71f8-96b1-f32647704573".parse()?;
        let created_by_id = "97054cdb-781c-4f40-a489-b43373d75bf0".parse()?;
        let reference_id = Some("fd48ade1-a817-431b-8ada-6faea8c9f9dd".parse()?);

        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::InventoryReservationView,
            PrintWithOwner {
                data: InventoryReservationPrint::from((
                    test_inventory_reservation_full_builder()
                        .id(inventory_reservation_id)
                        .reference_id(reference_id)
                        .created_by(test_user_builder().id(created_by_id).build()?)
                        .inventory(test_inventory_full_builder().id(inventory_id).build()?)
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
