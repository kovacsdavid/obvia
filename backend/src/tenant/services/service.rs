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
use crate::tenant::owner_profile::dto::print::PrintWithOwner;
use crate::tenant::owner_profile::model::test_owner_profile_full_builder;
use crate::tenant::services::dto::print::ServicesFullPrint;
use crate::tenant::services::dto::user_input::ServiceUserInput;
use crate::tenant::services::model::{
    Service as ServiceModel, ServiceFull, test_service_full_builder,
};
use crate::tenant::services::types::service::{ServiceFilterBy, ServiceOrderBy};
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
pub enum ServicesServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,

    #[error("A megadott névvel már létezik szolgáltatás a rendszerben!")]
    ServiceExists,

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

    #[error("BuilderError: {0}")]
    BuilderError(#[from] CommonBuilderError),

    #[error("UuidError: {0}")]
    UuidError(#[from] uuid::Error),

    #[error("Claims error: {0}")]
    ClaimsError(#[from] ClaimsError),
}

impl From<BaseServiceError> for ServicesServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => ServicesServiceError::Unauthorized,
        }
    }
}

impl From<ServicesServiceError> for AppError {
    fn from(value: ServicesServiceError) -> Self {
        match value {
            ServicesServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            ServicesServiceError::ServiceExists => (
                Level::DEBUG,
                StatusCode::CONFLICT,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            ServicesServiceError::UnprocessableEntry(_) => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            ServicesServiceError::Repository(RepositoryError::Database(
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

pub enum ServicesSelectLists {
    Currencies,
    Taxes,
    UnitsOfMeasure,
}

impl FromStr for ServicesSelectLists {
    type Err = ServicesServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "currencies" => Ok(Self::Currencies),
            "taxes" => Ok(Self::Taxes),
            "units_of_measure" => Ok(Self::UnitsOfMeasure),
            _ => Err(ServicesServiceError::InvalidSelectList),
        }
    }
}

type ServicesServiceResult<T> = Result<T, ServicesServiceError>;

pub trait ServiceService {
    fn insert(
        &self,
        payload: &ServiceUserInput,
    ) -> impl Future<Output = ServicesServiceResult<ServiceModel>> + Send;
    fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> impl Future<Output = ServicesServiceResult<Vec<SelectOption>>> + Send;
    fn get_full(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = ServicesServiceResult<ServiceFull>> + Send;
    fn get(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = ServicesServiceResult<ServiceModel>> + Send;
    fn update(
        &self,
        payload: &ServiceUserInput,
    ) -> impl Future<Output = ServicesServiceResult<ServiceModel>> + Send;
    fn delete(&self, payload: Uuid) -> impl Future<Output = ServicesServiceResult<()>> + Send;
    fn get_paged(
        &self,
        get_query: &ResourceQuery<ServiceOrderBy, ServiceFilterBy>,
    ) -> impl Future<Output = ServicesServiceResult<(PaginatorMeta, Vec<ServiceFull>)>> + Send;
    fn print(&self, payload: Uuid) -> impl Future<Output = ServicesServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(&self, path: &Path)
    -> impl Future<Output = ServicesServiceResult<()>> + Sync;
}

impl<T> ServiceService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(&self, payload: &ServiceUserInput) -> ServicesServiceResult<ServiceModel> {
        self.app_state()
            .services_repo(self.active_tenant()?)?
            .insert(payload, self.claims()?.sub())
            .await
            .map_err(|e| {
                if e.is_unique_violation() {
                    ServicesServiceError::ServiceExists
                } else {
                    e.into()
                }
            })
    }

    async fn get_full(&self, payload: Uuid) -> ServicesServiceResult<ServiceFull> {
        Ok(self
            .app_state()
            .services_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }

    async fn get(&self, payload: Uuid) -> ServicesServiceResult<ServiceModel> {
        Ok(self
            .app_state()
            .services_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }

    async fn update(&self, payload: &ServiceUserInput) -> ServicesServiceResult<ServiceModel> {
        if !payload.id.is_present() {
            return Err(ServicesServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }
        Ok(self
            .app_state()
            .services_repo(self.active_tenant()?)?
            .update(payload, self.claims()?.sub())
            .await?)
    }
    async fn delete(&self, payload: Uuid) -> ServicesServiceResult<()> {
        Ok(self
            .app_state()
            .services_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }

    async fn get_paged(
        &self,
        get_query: &ResourceQuery<ServiceOrderBy, ServiceFilterBy>,
    ) -> ServicesServiceResult<(PaginatorMeta, Vec<ServiceFull>)> {
        Ok(self
            .app_state()
            .services_repo(self.active_tenant()?)?
            .get_paged(get_query)
            .await?)
    }

    async fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> ServicesServiceResult<Vec<SelectOption>> {
        let active_tenant = self.active_tenant()?;
        match ServicesSelectLists::from_str(select_list)? {
            ServicesSelectLists::Currencies => Ok(self
                .app_state()
                .currencies_repo(active_tenant)?
                .get_all_countries_select_list_items()
                .await?),
            ServicesSelectLists::Taxes => Ok(self
                .app_state()
                .taxes_repo(active_tenant)?
                .get_select_list_items()
                .await?),
            ServicesSelectLists::UnitsOfMeasure => Ok(self
                .app_state()
                .services_repo(self.active_tenant()?)?
                .get_units_of_measure_select_list()
                .await?),
        }
    }

    async fn print(&self, payload: Uuid) -> ServicesServiceResult<Vec<u8>> {
        let tz = self.claims()?.tz()?;
        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::ServiceView,
            PrintWithOwner {
                data: ServicesFullPrint::from((
                    self.app_state()
                        .services_repo(self.active_tenant()?)?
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
    async fn print_snapshot(&self, path: &Path) -> ServicesServiceResult<()> {
        let service_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse()?;
        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::ServiceView,
            PrintWithOwner {
                data: ServicesFullPrint::from((
                    test_service_full_builder().id(service_id).build()?,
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
