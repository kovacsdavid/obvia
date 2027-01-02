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
#[double]
use crate::common::pdf::PdfGenerator;
use crate::common::pdf::{PdfGenError, PdfTemplates};
use crate::common::query_parser::ResourceQuery;
use crate::common::service::{BaseService, BaseServiceError};
use crate::common::{AppStateInterface, CommonBuilderError, TEST_TZ};
use crate::manager::auth::dto::claims::ClaimsError;
use crate::tenant::customers::dto::print::CustomerFullPrint;
use crate::tenant::customers::dto::user_input::CustomerUserInput;
use crate::tenant::customers::model::{Customer, CustomerFull, test_customer_full_builder};
use crate::tenant::customers::types::customer::{CustomerFilterBy, CustomerOrderBy};
use crate::tenant::owner_profile::dto::print::PrintWithOwner;
use crate::tenant::owner_profile::model::test_owner_profile_full_builder;
use crate::tenant::users::model::test_user_builder;
use axum::http::StatusCode;
use mockall_double::double;
use serde_json::json;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use thiserror::Error;
use tracing::Level;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum CustomersServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,

    #[error("Hiba történt az adatok feldolgozása során: {0}")]
    UnprocessableEntry(&'static str),

    #[error("A megadot e-mail címmel már létezik vevő a rendszerben!")]
    CustomerExists,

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

impl From<BaseServiceError> for CustomersServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => CustomersServiceError::Unauthorized,
        }
    }
}

impl From<CustomersServiceError> for AppError {
    fn from(value: CustomersServiceError) -> Self {
        match value {
            CustomersServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            CustomersServiceError::CustomerExists => (
                Level::DEBUG,
                StatusCode::CONFLICT,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            CustomersServiceError::UnprocessableEntry(_) => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            CustomersServiceError::Repository(RepositoryError::Database(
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

type CustomersServiceResult<T> = Result<T, CustomersServiceError>;

pub trait CustomerService {
    fn insert(
        &self,
        payload: &CustomerUserInput,
    ) -> impl Future<Output = CustomersServiceResult<Customer>> + Send;
    fn get_full(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = CustomersServiceResult<CustomerFull>> + Send;
    fn get(&self, payload: Uuid) -> impl Future<Output = CustomersServiceResult<Customer>> + Send;
    fn update(
        &self,
        payload: &CustomerUserInput,
    ) -> impl Future<Output = CustomersServiceResult<Customer>> + Send;
    fn delete(&self, payload: Uuid) -> impl Future<Output = CustomersServiceResult<()>>;
    fn get_paged(
        &self,
        get_query: &ResourceQuery<CustomerOrderBy, CustomerFilterBy>,
    ) -> impl Future<Output = CustomersServiceResult<(PaginatorMeta, Vec<CustomerFull>)>> + Send;
    fn print(&self, payload: Uuid) -> impl Future<Output = CustomersServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(
        &self,
        path: &Path,
    ) -> impl Future<Output = CustomersServiceResult<()>> + Send;
}

impl<T> CustomerService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(&self, payload: &CustomerUserInput) -> CustomersServiceResult<Customer> {
        self.app_state()
            .customers_repo(self.active_tenant()?)?
            .insert(payload, self.claims()?.sub())
            .await
            .map_err(|e| {
                if e.is_unique_violation() {
                    CustomersServiceError::CustomerExists
                } else {
                    e.into()
                }
            })
    }
    async fn get_full(&self, payload: Uuid) -> CustomersServiceResult<CustomerFull> {
        Ok(self
            .app_state()
            .customers_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }
    async fn get(&self, payload: Uuid) -> CustomersServiceResult<Customer> {
        Ok(self
            .app_state()
            .customers_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }
    async fn update(&self, payload: &CustomerUserInput) -> CustomersServiceResult<Customer> {
        if !payload.id.is_present() {
            return Err(CustomersServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }
        Ok(self
            .app_state()
            .customers_repo(self.active_tenant()?)?
            .update(payload, self.claims()?.sub())
            .await?)
    }
    async fn delete(&self, payload: Uuid) -> CustomersServiceResult<()> {
        Ok(self
            .app_state()
            .customers_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }
    async fn get_paged(
        &self,
        query: &ResourceQuery<CustomerOrderBy, CustomerFilterBy>,
    ) -> CustomersServiceResult<(PaginatorMeta, Vec<CustomerFull>)> {
        Ok(self
            .app_state()
            .customers_repo(self.active_tenant()?)?
            .get_paged(query)
            .await?)
    }
    async fn print(&self, payload: Uuid) -> CustomersServiceResult<Vec<u8>> {
        let tz = self.claims()?.tz()?;
        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::CustomerView,
            PrintWithOwner {
                data: CustomerFullPrint::from((
                    self.app_state()
                        .customers_repo(self.active_tenant()?)?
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
    async fn print_snapshot(&self, path: &Path) -> CustomersServiceResult<()> {
        let customer_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse()?;
        let created_by_id = "97054cdb-781c-4f40-a489-b43373d75bf0".parse()?;
        let customer = test_customer_full_builder()
            .id(customer_id)
            .created_by(test_user_builder().id(created_by_id).build()?)
            .build()?;
        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::CustomerView,
            PrintWithOwner {
                data: CustomerFullPrint::from((customer, *TEST_TZ)),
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
