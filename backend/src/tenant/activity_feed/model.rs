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

use crate::{
    common::{CommonBuilderError, TEST_TIME},
    tenant::users::model::test_user_builder,
};
use chrono::{DateTime, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::tenant::users::model::User;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct ActivityFeed {
    pub id: Uuid,
    pub resource_id: Uuid,
    pub resource_type: String,
    pub activity_type: String,
    pub content: String,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Builder, utoipa::ToSchema)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct ActivityFeedFull {
    pub id: Uuid,
    pub resource_id: Uuid,
    pub resource_type: String,
    pub activity_type: String,
    pub content: String,
    pub created_by: User,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<(ActivityFeed, User)> for ActivityFeedFull {
    fn from((activity_feed, user): (ActivityFeed, User)) -> Self {
        Self {
            id: activity_feed.id,
            resource_id: activity_feed.resource_id,
            resource_type: activity_feed.resource_type,
            activity_type: activity_feed.activity_type,
            content: activity_feed.content,
            created_by: user,
            created_at: activity_feed.created_at,
            updated_at: activity_feed.updated_at,
            deleted_at: activity_feed.deleted_at,
        }
    }
}

pub fn test_activity_feed_full_builder() -> ActivityFeedFullBuilder {
    let mut builder = ActivityFeedFullBuilder::default();
    builder
        .id(Uuid::now_v7())
        .resource_id(Uuid::now_v7())
        .resource_type("worksheets".to_string())
        .activity_type("comment".to_string())
        .content("Test content".to_string())
        .created_by(test_user_builder().build().unwrap())
        .created_at(*TEST_TIME)
        .updated_at(*TEST_TIME)
        .deleted_at(None);

    builder
}
