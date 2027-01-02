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
use crate::tenant::taxes::dto::print::TaxPrint;
use crate::tenant::taxes::dto::user_input::TaxUserInput;
use crate::tenant::taxes::model::{Tax, TaxFull, test_tax_full_builder};
use crate::tenant::taxes::types::{TaxFilterBy, TaxOrderBy};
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
pub enum TaxesServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,

    #[error("Hiba történt az adatok feldolgozása során: {0}")]
    UnprocessableEntry(&'static str),

    #[error("Az adó már létrehozásra került a rendszerben")]
    TaxExists,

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
}

impl From<BaseServiceError> for TaxesServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => TaxesServiceError::Unauthorized,
        }
    }
}

impl From<TaxesServiceError> for AppError {
    fn from(value: TaxesServiceError) -> Self {
        match value {
            TaxesServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            TaxesServiceError::TaxExists => (
                Level::DEBUG,
                StatusCode::CONFLICT,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            TaxesServiceError::UnprocessableEntry(_) | TaxesServiceError::InvalidSelectList => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            TaxesServiceError::Repository(RepositoryError::Database(sqlx::Error::RowNotFound)) => (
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

pub enum TaxesSelectLists {
    Countries,
}

impl FromStr for TaxesSelectLists {
    type Err = TaxesServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "countries" => Ok(Self::Countries),
            _ => Err(TaxesServiceError::InvalidSelectList),
        }
    }
}

type TaxesServiceResult<T> = Result<T, TaxesServiceError>;

pub trait TaxService {
    fn insert(
        &self,
        payload: &TaxUserInput,
    ) -> impl Future<Output = TaxesServiceResult<Tax>> + Send;
    fn get_full(&self, payload: Uuid) -> impl Future<Output = TaxesServiceResult<TaxFull>> + Send;
    fn get(&self, payload: Uuid) -> impl Future<Output = TaxesServiceResult<Tax>> + Send;
    fn update(
        &self,
        payload: &TaxUserInput,
    ) -> impl Future<Output = TaxesServiceResult<Tax>> + Send;
    fn delete(&self, payload: Uuid) -> impl Future<Output = TaxesServiceResult<()>> + Send;
    fn get_paged(
        &self,
        get_query: &ResourceQuery<TaxOrderBy, TaxFilterBy>,
    ) -> impl Future<Output = TaxesServiceResult<(PaginatorMeta, Vec<TaxFull>)>> + Send;

    fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> impl Future<Output = TaxesServiceResult<Vec<SelectOption>>> + Send;
    fn print(&self, payload: Uuid) -> impl Future<Output = TaxesServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(&self, path: &Path) -> impl Future<Output = TaxesServiceResult<()>> + Sync;
}

impl<T> TaxService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(&self, payload: &TaxUserInput) -> TaxesServiceResult<Tax> {
        self.app_state()
            .taxes_repo(self.active_tenant()?)?
            .insert(payload, self.claims()?.sub())
            .await
            .map_err(|e| {
                if e.is_unique_violation() {
                    TaxesServiceError::TaxExists
                } else {
                    e.into()
                }
            })
    }

    async fn get_full(&self, payload: Uuid) -> TaxesServiceResult<TaxFull> {
        Ok(self
            .app_state()
            .taxes_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }

    async fn get(&self, payload: Uuid) -> TaxesServiceResult<Tax> {
        Ok(self
            .app_state()
            .taxes_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }

    async fn update(&self, payload: &TaxUserInput) -> TaxesServiceResult<Tax> {
        if !payload.id.is_present() {
            return Err(TaxesServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }
        Ok(self
            .app_state()
            .taxes_repo(self.active_tenant()?)?
            .update(payload)
            .await?)
    }
    async fn delete(&self, payload: Uuid) -> TaxesServiceResult<()> {
        Ok(self
            .app_state()
            .taxes_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }

    async fn get_paged(
        &self,
        get_query: &ResourceQuery<TaxOrderBy, TaxFilterBy>,
    ) -> TaxesServiceResult<(PaginatorMeta, Vec<TaxFull>)> {
        Ok(self
            .app_state()
            .taxes_repo(self.active_tenant()?)?
            .get_paged(get_query)
            .await?)
    }

    async fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> TaxesServiceResult<Vec<SelectOption>> {
        match TaxesSelectLists::from_str(select_list)? {
            TaxesSelectLists::Countries => Ok(self
                .app_state()
                .address_repo(self.active_tenant()?)?
                .get_all_countries_select_list_items()
                .await?),
        }
    }

    async fn print(&self, payload: Uuid) -> TaxesServiceResult<Vec<u8>> {
        let tz = self.claims()?.tz()?;
        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::TaxView,
            PrintWithOwner {
                data: TaxPrint::from((
                    self.app_state()
                        .taxes_repo(self.active_tenant()?)?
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
    async fn print_snapshot(&self, path: &Path) -> TaxesServiceResult<()> {
        let tax_id = "4f321721-37c6-4e91-8e42-6281c36937bc"
            .parse()
            .map_err(|e: uuid::Error| TaxesServiceError::ParseError(e.to_string()))?;
        let created_by_id = "97054cdb-781c-4f40-a489-b43373d75bf0"
            .parse()
            .map_err(|e: uuid::Error| TaxesServiceError::ParseError(e.to_string()))?;
        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::TaxView,
            PrintWithOwner {
                data: TaxPrint::from((
                    test_tax_full_builder()
                        .id(tax_id)
                        .created_by(test_user_builder().id(created_by_id).build()?)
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
