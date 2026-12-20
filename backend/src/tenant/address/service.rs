/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2026 Kovács Dávid <kapcsolat@kovacsdavid.dev>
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

use std::str::FromStr;

use crate::common::{
    AppStateInterface,
    error::{
        RepositoryError,
        v2::{AppError, AppErrorVisibility},
    },
    model::SelectOption,
    service::{BaseService, BaseServiceError},
};
use axum::http::StatusCode;
use serde_json::json;
use thiserror::Error;
use tracing::Level;

#[derive(Debug, Error)]
pub enum AddressServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,

    #[error("A lista nem létezik")]
    InvalidSelectList,
}

impl From<BaseServiceError> for AddressServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => AddressServiceError::Unauthorized,
        }
    }
}

impl From<AddressServiceError> for AppError {
    fn from(value: AddressServiceError) -> Self {
        match value {
            AddressServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            AddressServiceError::InvalidSelectList => (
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

pub enum AddressSelectLists {
    Countries,
    Settlements,
}

impl FromStr for AddressSelectLists {
    type Err = AddressServiceError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "countries" => Ok(Self::Countries),
            "settlements" => Ok(Self::Settlements),
            _ => Err(AddressServiceError::InvalidSelectList),
        }
    }
}

type AddressServiceResult<T> = Result<T, AddressServiceError>;

pub trait AddressService {
    fn get_select_list_items(
        &self,
        select_list: Option<&str>,
        select_param: Option<&str>,
    ) -> impl Future<Output = AddressServiceResult<Vec<SelectOption>>> + Send;
}

impl<T> AddressService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn get_select_list_items(
        &self,
        select_list: Option<&str>,
        select_param: Option<&str>,
    ) -> AddressServiceResult<Vec<SelectOption>> {
        let list = select_list.ok_or(AddressServiceError::InvalidSelectList)?;
        let active_tenant = self.active_tenant()?;
        match AddressSelectLists::from_str(list)? {
            AddressSelectLists::Countries => Ok(self
                .app_state()
                .address_repo(active_tenant)?
                .get_all_countries_select_list_items()
                .await?),
            AddressSelectLists::Settlements => Ok(self
                .app_state()
                .address_repo(active_tenant)?
                .get_latest_settlement_by_postal_code(
                    select_param.ok_or(AddressServiceError::InvalidSelectList)?,
                )
                .await?),
        }
    }
}
