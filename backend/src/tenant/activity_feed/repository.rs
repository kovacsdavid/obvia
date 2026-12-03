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

use std::collections::HashMap;

use crate::common::dto::PaginatorMeta;
use crate::common::error::{RepositoryError, RepositoryResult};
use crate::common::query_parser::ResourceQuery;
use crate::common::types::Empty;
use crate::common::value_object::ValueObjectRequired;
use crate::tenant::activity_feed::model::{ActivityFeed, ActivityFeedFull};
use crate::tenant::activity_feed::types::ResourceType;
use crate::tenant::users::{model::User, repository as user_repository};
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::PgPool;
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait ActivityFeedRepository: Send + Sync {
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<Empty, Empty>,
        resource_id: Uuid,
        resource_type: &ValueObjectRequired<ResourceType>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<ActivityFeedFull>)>;
}

#[async_trait]
impl ActivityFeedRepository for PgPool {
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<Empty, Empty>,
        resource_id: Uuid,
        resource_type: &ValueObjectRequired<ResourceType>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<ActivityFeedFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = sqlx::query_as(
            r#"
                SELECT COUNT(*)
                FROM comments
                WHERE deleted_at IS NULL
                    AND commentable_id = $1
                    AND commentable_type = $2
            "#,
        )
        .bind(resource_id)
        .bind(resource_type.as_str()?)
        .fetch_one(&mut *conn)
        .await?;

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let sql = r#"
            WITH normalized_feed AS (
                SELECT
                    comments.id AS id,
                    comments.commentable_id AS resource_id,
                    comments.commentable_type AS resource_type,
                    'comment' AS activity_type,
                    comments.comment AS content,
                    comments.created_by_id as created_by_id,
                    comments.created_at AS created_at,
                    comments.updated_at AS updated_at,
                    comments.deleted_at AS deleted_at
                FROM comments
                LEFT JOIN users ON comments.created_by_id = users.id
                WHERE comments.deleted_at IS NULL
                    AND comments.commentable_id = $1
                    AND comments.commentable_type = $2
            )
            SELECT *
            FROM normalized_feed
            ORDER BY created_at
        "#;

        let activity_feed_vec = sqlx::query_as::<_, ActivityFeed>(sql)
            .bind(resource_id)
            .bind(resource_type.as_str()?)
            .fetch_all(&mut *conn)
            .await?;

        let users: HashMap<Uuid, User> = user_repository::get_vec_archive(
            &mut *conn,
            &activity_feed_vec
                .iter()
                .map(|v| v.created_by_id)
                .collect::<Vec<Uuid>>(),
        )
        .await?
        .into_iter()
        .map(|v| (v.id, v))
        .collect();

        let mut activity_feed_full_vec = vec![];

        for activity_feed in activity_feed_vec {
            let user = users
                .get(&activity_feed.created_by_id)
                .ok_or(RepositoryError::InvalidState(
                    "user with given key was not loaded",
                ))?
                .clone();
            activity_feed_full_vec.push(ActivityFeedFull::from((activity_feed, user)));
        }

        Ok((
            PaginatorMeta {
                page: query_params.paging().page().unwrap_or(1).try_into()?,
                limit,
                total: total.0,
            },
            activity_feed_full_vec,
        ))
    }
}
