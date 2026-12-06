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

use crate::common::error::{RepositoryError, RepositoryResult};
use crate::tenant::address::repository as address_repository;
use crate::tenant::address::repository::{delete_by_id, insert, update};
use crate::tenant::owner_profile::dto::user_input::OwnerProfileUserInput;
use crate::tenant::owner_profile::model::{OwnerProfile, OwnerProfileFull};
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait OwnerProfileRepository: Send + Sync {
    async fn get(&self) -> RepositoryResult<OwnerProfile>;
    async fn get_full(&self) -> RepositoryResult<OwnerProfileFull>;
    async fn update(
        &self,
        owner_profile_user_input: &OwnerProfileUserInput,
        sub: Uuid,
    ) -> RepositoryResult<OwnerProfileFull>;
}

#[async_trait]
impl OwnerProfileRepository for PgPool {
    async fn get(&self) -> RepositoryResult<OwnerProfile> {
        let mut conn = self.acquire().await?;
        get(&mut *conn, false).await
    }
    async fn get_full(&self) -> RepositoryResult<OwnerProfileFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut *conn, false).await
    }
    async fn update(
        &self,
        owner_profile_user_input: &OwnerProfileUserInput,
        sub: Uuid,
    ) -> RepositoryResult<OwnerProfileFull> {
        let contact_name = match &owner_profile_user_input.contact_name {
            Some(v) => Some(v.as_str()?),
            None => None,
        };
        let id = owner_profile_user_input
            .id
            .as_uuid()
            .ok_or_else(|| RepositoryError::InvalidInput("id".to_string()))?;

        let mut tx = self.begin().await?;

        let owner_profile = get(&mut *tx, true).await?;

        let billing_address = match (
            owner_profile.billing_address,
            &owner_profile_user_input.billing_address,
        ) {
            (None, None) => None,
            (None, Some(address_user_input)) => {
                insert(&mut *tx, address_user_input, sub).await.ok()
            }
            (Some(current_address_id), None) => {
                delete_by_id(&mut *tx, current_address_id).await?;
                None
            }
            (Some(current_address_id), Some(address_user_input)) => {
                if let Some(user_address_id) = address_user_input.id.as_uuid()
                    && user_address_id == current_address_id
                {
                    update(&mut *tx, address_user_input).await.ok()
                } else {
                    return Err(RepositoryError::InvalidState(
                        "unexpected billing_address id missmatch",
                    ));
                }
            }
        };

        let mailing_address = match (
            owner_profile.mailing_address,
            &owner_profile_user_input.mailing_address,
        ) {
            (None, None) => None,
            (None, Some(address_user_input)) => {
                insert(&mut *tx, address_user_input, sub).await.ok()
            }
            (Some(current_address_id), None) => {
                delete_by_id(&mut *tx, current_address_id).await?;
                None
            }
            (Some(current_address_id), Some(address_user_input)) => {
                if let Some(user_address_id) = address_user_input.id.as_uuid()
                    && user_address_id == current_address_id
                {
                    update(&mut *tx, address_user_input).await.ok()
                } else {
                    return Err(RepositoryError::InvalidState(
                        "unexpected mailing_address id missmatch",
                    ));
                }
            }
        };

        let _ = sqlx::query_as::<_, OwnerProfile>(
            r#"
            UPDATE owner_profile
            SET name = $1,
                contact_name = $2,
                email = $3,
                website = $4,
                document_prefix = $5,
                phone_number = $6,
                owner_profile_type = $7,
                billing_address = $8,
                mailing_address = $9
            WHERE id = $10
            RETURNING *
            "#,
        )
        .bind(owner_profile_user_input.name.as_str()?)
        .bind(contact_name)
        .bind(owner_profile_user_input.email.as_str()?)
        .bind(owner_profile_user_input.website.as_str())
        .bind(owner_profile_user_input.document_prefix.as_str())
        .bind(owner_profile_user_input.phone_number.as_str())
        .bind(owner_profile_user_input.owner_profile_type.as_str()?)
        .bind(billing_address.map(|v| v.id))
        .bind(mailing_address.map(|v| v.id))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(self.get_full().await?)
    }
}

pub async fn get(
    conn: &mut sqlx::PgConnection,
    for_update: bool,
) -> RepositoryResult<OwnerProfile> {
    let for_update = match for_update {
        true => "FOR UPDATE OF owner_profile",
        false => "",
    }; // Safety: generated value

    Ok(sqlx::query_as::<_, OwnerProfile>(AssertSqlSafe(format!(
        r#"
                SELECT *
                FROM owner_profile
                {for_update}
                LIMIT 1
            "#
    )))
    .fetch_one(conn)
    .await?)
}

pub async fn get_full(
    conn: &mut sqlx::PgConnection,
    for_update: bool,
) -> RepositoryResult<OwnerProfileFull> {
    let owner_profile = get(&mut *conn, for_update).await?;
    load_related(&mut *conn, owner_profile).await
}

pub async fn load_related(
    conn: &mut sqlx::PgConnection,
    owner_profile: OwnerProfile,
) -> RepositoryResult<OwnerProfileFull> {
    let billing_address = if let Some(billing_address) = owner_profile.billing_address {
        Some(address_repository::get_full(&mut *conn, billing_address).await?)
    } else {
        None
    };

    let mailing_address = if let Some(mailing_address) = owner_profile.mailing_address {
        Some(address_repository::get_full(&mut *conn, mailing_address).await?)
    } else {
        None
    };

    Ok(OwnerProfileFull::from((
        owner_profile,
        billing_address,
        mailing_address,
    )))
}
