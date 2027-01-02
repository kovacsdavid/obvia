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
use crate::common::value_object::ValueObjectError;
use crate::common::{AppStateInterface, TEST_TZ};
use crate::manager::auth::dto::claims::ClaimsError;
use crate::tenant::owner_profile::dto::print::PrintWithOwner;
use crate::tenant::owner_profile::model::test_owner_profile_full_builder;
use crate::tenant::products::dto::print::ProductsPrint;
use crate::tenant::products::dto::user_input::ProductUserInput;
use crate::tenant::products::model::{
    Product, ProductFull, test_product_full_builder, test_unit_of_measure_builder,
};
use crate::tenant::products::types::product::{ProductFilterBy, ProductOrderBy};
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
pub enum ProductsServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,

    #[error("Invalid state")]
    InvalidState,

    #[error("A lista nem létezik")]
    InvalidSelectList,

    #[error("Hiba történt az adatok feldolgozása során: {0}")]
    UnprocessableEntry(&'static str),

    #[error("ValueObjectError: {0}")]
    ValueObjectError(#[from] ValueObjectError),

    #[error("PdfGen error: {0}")]
    PdfGenError(#[from] PdfGenError),

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),

    #[error("UuidError: {0}")]
    UuidError(#[from] uuid::Error),

    #[error("Claims error: {0}")]
    ClaimsError(#[from] ClaimsError),
}

impl From<BaseServiceError> for ProductsServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => ProductsServiceError::Unauthorized,
        }
    }
}

impl From<ProductsServiceError> for AppError {
    fn from(value: ProductsServiceError) -> Self {
        match value {
            ProductsServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            ProductsServiceError::UnprocessableEntry(_) => (
                Level::DEBUG,
                StatusCode::UNPROCESSABLE_ENTITY,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            ProductsServiceError::Repository(RepositoryError::Database(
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

type ProductsServiceResult<T> = Result<T, ProductsServiceError>;

pub enum ProductsSelectLists {
    UnitsOfMeasure,
}

impl FromStr for ProductsSelectLists {
    type Err = ProductsServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "units_of_measure" => Ok(Self::UnitsOfMeasure),
            _ => Err(Self::Err::InvalidSelectList),
        }
    }
}

pub trait ProductService {
    fn insert(
        &self,
        payload: &ProductUserInput,
    ) -> impl Future<Output = ProductsServiceResult<Product>> + Send;
    fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> impl Future<Output = ProductsServiceResult<Vec<SelectOption>>> + Send;
    fn get_full(
        &self,
        payload: Uuid,
    ) -> impl Future<Output = ProductsServiceResult<ProductFull>> + Send;
    fn get(&self, payload: Uuid) -> impl Future<Output = ProductsServiceResult<Product>> + Send;
    fn update(
        &self,
        payload: &ProductUserInput,
    ) -> impl Future<Output = ProductsServiceResult<Product>> + Send;
    fn delete(&self, payload: Uuid) -> impl Future<Output = ProductsServiceResult<()>> + Send;
    fn get_paged(
        &self,
        get_query: &ResourceQuery<ProductOrderBy, ProductFilterBy>,
    ) -> impl Future<Output = ProductsServiceResult<(PaginatorMeta, Vec<ProductFull>)>> + Send;
    fn print(&self, payload: Uuid) -> impl Future<Output = ProductsServiceResult<Vec<u8>>> + Send;
    fn print_snapshot(&self, path: &Path)
    -> impl Future<Output = ProductsServiceResult<()>> + Sync;
}

impl<T> ProductService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn insert(&self, payload: &ProductUserInput) -> ProductsServiceResult<Product> {
        Ok(self
            .app_state()
            .products_repo(self.active_tenant()?)?
            .insert(payload, self.claims()?.sub())
            .await?)
    }

    async fn get_select_list_items(
        &self,
        select_list: &str,
    ) -> ProductsServiceResult<Vec<SelectOption>> {
        match ProductsSelectLists::from_str(select_list)? {
            ProductsSelectLists::UnitsOfMeasure => Ok(self
                .app_state()
                .products_repo(self.active_tenant()?)?
                .get_units_of_measure_select_list()
                .await?),
        }
    }

    async fn get_full(&self, payload: Uuid) -> ProductsServiceResult<ProductFull> {
        Ok(self
            .app_state()
            .products_repo(self.active_tenant()?)?
            .get_full(payload)
            .await?)
    }

    async fn get(&self, payload: Uuid) -> ProductsServiceResult<Product> {
        Ok(self
            .app_state()
            .products_repo(self.active_tenant()?)?
            .get(payload)
            .await?)
    }

    async fn update(&self, payload: &ProductUserInput) -> ProductsServiceResult<Product> {
        if !payload.id.is_present() {
            return Err(ProductsServiceError::UnprocessableEntry(
                "Az azonosító megadása kötelező!",
            ));
        }
        Ok(self
            .app_state()
            .products_repo(self.active_tenant()?)?
            .update(payload, self.claims()?.sub())
            .await?)
    }
    async fn delete(&self, payload: Uuid) -> ProductsServiceResult<()> {
        Ok(self
            .app_state()
            .products_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }
    async fn get_paged(
        &self,
        get_query: &ResourceQuery<ProductOrderBy, ProductFilterBy>,
    ) -> ProductsServiceResult<(PaginatorMeta, Vec<ProductFull>)> {
        Ok(self
            .app_state()
            .products_repo(self.active_tenant()?)?
            .get_paged(get_query)
            .await?)
    }

    async fn print(&self, payload: Uuid) -> ProductsServiceResult<Vec<u8>> {
        let tz = self.claims()?.tz()?;
        Ok(PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::ProductView,
            PrintWithOwner {
                data: ProductsPrint::from((
                    self.app_state()
                        .products_repo(self.active_tenant()?)?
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

    async fn print_snapshot(&self, path: &Path) -> ProductsServiceResult<()> {
        let product_id = "4f321721-37c6-4e91-8e42-6281c36937bc".parse()?;
        let created_by_id = "97054cdb-781c-4f40-a489-b43373d75bf0".parse()?;
        let unit_of_measure_id = "0237354a-21ab-46f4-a4ca-b21cb08561d7".parse()?;

        let pdf = PdfGenerator::gen_pdf_temporary(
            &PdfTemplates::ProductView,
            PrintWithOwner {
                data: ProductsPrint::from((
                    test_product_full_builder()
                        .id(product_id)
                        .unit_of_measure(
                            test_unit_of_measure_builder()
                                .id(unit_of_measure_id)
                                .build()
                                .unwrap(),
                        )
                        .created_by(test_user_builder().id(created_by_id).build().unwrap())
                        .build()
                        .unwrap(),
                    *TEST_TZ,
                )),
                owner_profile: (
                    test_owner_profile_full_builder()
                        .id(Uuid::from_u128(0xde6c4563640e483cad2dd47b1c9115b7))
                        .build()
                        .unwrap(),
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
