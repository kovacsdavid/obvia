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

use std::fmt::{Debug, Display};

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::Level;

use crate::{
    common::{
        error::v2::{AppError, AppErrorVisibility},
        types::UuidVO,
        value_object::{ValueObjectError, ValueObjectOptional, ValueObjectRequired},
    },
    tenant::comments::types::{Comment, CommentableType},
};

#[derive(Clone, Deserialize, Serialize, utoipa::ToSchema)]
pub struct CommentUserInputHelper {
    pub id: Option<String>,
    pub commentable_type: String,
    pub commentable_id: String,
    pub comment: String,
}

impl Debug for CommentUserInputHelper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommentUserInputHelper")
            .field("id", &self.id)
            .field("commentable_type", &self.commentable_type)
            .field("commentable_id", &self.commentable_id)
            .field("comment", &"[comment]")
            .finish()
    }
}

#[derive(Debug, Serialize, Default)]
pub struct CommentUserInputError {
    pub id: Option<String>,
    pub commentable_type: Option<String>,
    pub commentable_id: Option<String>,
    pub comment: Option<String>,
}

impl CommentUserInputError {
    pub fn is_empty(&self) -> bool {
        self.id.is_none()
            && self.commentable_type.is_none()
            && self.commentable_id.is_none()
            && self.comment.is_none()
    }
}

impl Display for CommentUserInputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => write!(f, "CommentUserInputError: {}", json),
            Err(e) => write!(f, "CommentUserInputError: {}", e),
        }
    }
}

impl From<CommentUserInputError> for AppError {
    fn from(value: CommentUserInputError) -> Self {
        (
            Level::DEBUG,
            StatusCode::UNPROCESSABLE_ENTITY,
            AppErrorVisibility::UserFacing,
            json!({
                "message": "Kérjük ellenőrizze a hibás mezőket!",
                "fields": value
            }),
        )
            .into()
    }
}

impl From<ValueObjectError> for CommentUserInputError {
    fn from(_: ValueObjectError) -> Self {
        Self::default()
    }
}

#[derive(Clone, PartialEq)]
pub struct CommentUserInput {
    pub id: ValueObjectOptional<UuidVO>,
    pub commentable_type: ValueObjectRequired<CommentableType>,
    pub commentable_id: ValueObjectRequired<UuidVO>,
    pub comment: ValueObjectRequired<Comment>,
}

impl Debug for CommentUserInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommentUserInput")
            .field("id", &self.id)
            .field("commentable_type", &self.commentable_type)
            .field("commentable_id", &self.commentable_id)
            .field("comment", &"[comment]")
            .finish()
    }
}

impl TryFrom<CommentUserInputHelper> for CommentUserInput {
    type Error = CommentUserInputError;
    fn try_from(value: CommentUserInputHelper) -> Result<Self, Self::Error> {
        let mut error = CommentUserInputError::default();

        let id = value
            .id
            .unwrap_or("".to_owned())
            .parse::<ValueObjectOptional<UuidVO>>()
            .inspect_err(|e| {
                error.id = Some(e.to_string());
            });

        let commentable_type = value
            .commentable_type
            .parse::<ValueObjectRequired<CommentableType>>()
            .inspect_err(|e| {
                error.commentable_type = Some(e.to_string());
            });

        let commentable_id = value
            .commentable_id
            .parse::<ValueObjectRequired<UuidVO>>()
            .inspect_err(|e| {
                error.commentable_id = Some(e.to_string());
            });

        let comment = value
            .comment
            .parse::<ValueObjectRequired<Comment>>()
            .inspect_err(|e| {
                error.comment = Some(e.to_string());
            });

        if error.is_empty() {
            Ok(CommentUserInput {
                id: id?,
                commentable_type: commentable_type?,
                commentable_id: commentable_id?,
                comment: comment?,
            })
        } else {
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn valid_comment_user_input() {
        let commentable_id = Uuid::now_v7();
        let cui = CommentUserInput::try_from(CommentUserInputHelper {
            id: None,
            commentable_type: String::from("customers"),
            commentable_id: commentable_id.to_string(),
            comment: String::from("comment"),
        })
        .unwrap();
        assert_eq!(cui.commentable_type.as_str().unwrap(), "customers");
        assert_eq!(cui.commentable_id.as_uuid().unwrap(), commentable_id);
        assert_eq!(cui.comment.as_str().unwrap(), "comment");
    }
    #[test]
    fn invalid_comment_user_input() {
        let cuie = CommentUserInput::try_from(CommentUserInputHelper {
            id: Some(String::from("asd")),
            commentable_type: String::from(""),
            commentable_id: String::from("asd"),
            comment: String::from(""),
        })
        .unwrap_err();
        assert_eq!(cuie.id.unwrap(), UuidVO::PARSE_ERROR);
        assert_eq!(cuie.commentable_type.unwrap(), ValueObjectError::REQUIRED);
        assert_eq!(cuie.commentable_id.unwrap(), UuidVO::PARSE_ERROR);
        assert_eq!(cuie.comment.unwrap(), ValueObjectError::REQUIRED);
    }
}
