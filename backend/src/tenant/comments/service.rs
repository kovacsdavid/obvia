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

use crate::common::AppStateInterface;
use crate::common::error::RepositoryError;
use crate::common::error::v2::{AppError, AppErrorVisibility};
use crate::common::service::{BaseService, BaseServiceError};
use crate::tenant::comments::dto::CommentUserInput;
use crate::tenant::comments::model::Comment;
use axum::http::StatusCode;
use serde_json::json;
use thiserror::Error;
use tracing::Level;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum CommentsServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hozzáférés megtagadva!")]
    Unauthorized,
}

impl From<BaseServiceError> for CommentsServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => CommentsServiceError::Unauthorized,
        }
    }
}

impl From<CommentsServiceError> for AppError {
    fn from(value: CommentsServiceError) -> Self {
        match value {
            CommentsServiceError::Unauthorized => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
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

type CommentsServiceResult<T> = Result<T, CommentsServiceError>;

pub trait CommentService {
    fn post(
        &self,
        payload: &CommentUserInput,
    ) -> impl Future<Output = CommentsServiceResult<Comment>> + Send;
    fn delete(&self, payload: Uuid) -> impl Future<Output = CommentsServiceResult<()>>;
}

impl<T> CommentService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn post(&self, payload: &CommentUserInput) -> CommentsServiceResult<Comment> {
        Ok(self
            .app_state()
            .comments_repo(self.active_tenant()?)?
            .post(payload, self.claims()?.sub())
            .await?)
    }

    async fn delete(&self, payload: Uuid) -> CommentsServiceResult<()> {
        Ok(self
            .app_state()
            .comments_repo(self.active_tenant()?)?
            .delete_by_id(payload)
            .await?)
    }
}
