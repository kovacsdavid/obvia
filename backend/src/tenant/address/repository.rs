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

use std::collections::HashMap;

use crate::common::error::{RepositoryError, RepositoryResult};
use crate::common::model::SelectOption;
use crate::tenant::address::dto::user_input::AddressUserInput;
use crate::tenant::address::model::{Address, AddressFull, Country};
use crate::tenant::users::model::User;
use crate::tenant::users::repository as users_repository;
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::PgPool;
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait AddressRepository: Send + Sync {
    async fn get_all_countries_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn get_latest_settlement_by_postal_code(
        &self,
        postal_code: &str,
    ) -> RepositoryResult<Vec<SelectOption>>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<AddressFull>;
    async fn get_full_vec(&self, ids: &[Uuid]) -> RepositoryResult<Vec<AddressFull>>;
    async fn insert(
        &self,
        address_user_input: &AddressUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Address>;
    async fn update(&self, address_user_input: &AddressUserInput) -> RepositoryResult<Address>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl AddressRepository for PgPool {
    async fn get_all_countries_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            r#"SELECT code as value, name as title FROM countries ORDER BY name"#,
        )
        .fetch_all(self)
        .await?)
    }
    async fn get_latest_settlement_by_postal_code(
        &self,
        postal_code: &str,
    ) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            r#"
                SELECT settlement as value, '' as title
                FROM address
                WHERE postal_code = $1
                ORDER BY updated_at DESC
                LIMIT 1
            "#,
        )
        .bind(postal_code)
        .fetch_all(self)
        .await?)
    }
    async fn get_full(&self, id: Uuid) -> RepositoryResult<AddressFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut *conn, id).await
    }
    async fn get_full_vec(&self, ids: &[Uuid]) -> RepositoryResult<Vec<AddressFull>> {
        let mut conn = self.acquire().await?;
        get_full_vec(&mut *conn, ids).await
    }
    async fn insert(
        &self,
        address_user_input: &AddressUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Address> {
        let mut conn = self.acquire().await?;
        insert(&mut *conn, address_user_input, sub).await
    }
    async fn update(&self, address_user_input: &AddressUserInput) -> RepositoryResult<Address> {
        let mut conn = self.acquire().await?;
        update(&mut *conn, address_user_input).await
    }
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        let mut conn = self.acquire().await?;
        delete_by_id(&mut *conn, id).await
    }
}

pub async fn insert(
    executor: &mut sqlx::PgConnection,
    address_user_input: &AddressUserInput,
    sub: Uuid,
) -> RepositoryResult<Address> {
    Ok(sqlx::query_as::<_, Address>(
        r#"
            INSERT INTO address (
                type,
                country_code,
                postal_code,
                settlement,
                mailbox,
                topographic_number,
                name_of_public_space,
                type_of_public_space,
                house_number,
                building,
                stairway,
                floor,
                door,
                created_by_id
            ) VALUES (
                $1,
                $2,
                $3,
                $4,
                $5,
                $6,
                $7,
                $8,
                $9,
                $10,
                $11,
                $12,
                $13,
                $14
            )
            RETURNING *
        "#,
    )
    .bind(address_user_input.address_type.as_str()?)
    .bind(address_user_input.country_code.as_str()?)
    .bind(address_user_input.postal_code.as_str()?)
    .bind(address_user_input.settlement.as_str()?)
    .bind(address_user_input.mailbox.as_str())
    .bind(address_user_input.topographic_number.as_str())
    .bind(address_user_input.name_of_public_space.as_str())
    .bind(address_user_input.type_of_public_space.as_str())
    .bind(address_user_input.house_number.as_str())
    .bind(address_user_input.building.as_str())
    .bind(address_user_input.stairway.as_str())
    .bind(address_user_input.floor.as_str())
    .bind(address_user_input.door.as_str())
    .bind(sub)
    .fetch_one(executor)
    .await?)
}

pub async fn update(
    executor: &mut sqlx::PgConnection,
    address_user_input: &AddressUserInput,
) -> RepositoryResult<Address> {
    let address_id = address_user_input
        .id
        .as_uuid()
        .ok_or_else(|| RepositoryError::InvalidInput("address_id".to_string()))?;
    Ok(sqlx::query_as::<_, Address>(
        r#"
            UPDATE address
            SET type = $1,
                country_code = $2,
                postal_code = $3,
                settlement = $4,
                mailbox = $5,
                topographic_number = $6,
                name_of_public_space = $7,
                type_of_public_space = $8,
                house_number = $9,
                building = $10,
                stairway = $11,
                floor = $12,
                door = $13
            WHERE id = $14
                AND deleted_at IS NULL
            RETURNING *
        "#,
    )
    .bind(address_user_input.address_type.as_str()?)
    .bind(address_user_input.country_code.as_str()?)
    .bind(address_user_input.postal_code.as_str()?)
    .bind(address_user_input.settlement.as_str()?)
    .bind(address_user_input.mailbox.as_str())
    .bind(address_user_input.topographic_number.as_str())
    .bind(address_user_input.name_of_public_space.as_str())
    .bind(address_user_input.type_of_public_space.as_str())
    .bind(address_user_input.house_number.as_str())
    .bind(address_user_input.building.as_str())
    .bind(address_user_input.stairway.as_str())
    .bind(address_user_input.floor.as_str())
    .bind(address_user_input.door.as_str())
    .bind(address_id)
    .fetch_one(executor)
    .await?)
}

pub async fn delete_by_id(executor: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<()> {
    sqlx::query(
        r#"
        UPDATE address
        SET deleted_at = NOW()
        WHERE id = $1
            AND deleted_at IS NULL
        "#,
    )
    .bind(id)
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn get_full(
    executor: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<AddressFull> {
    let address = sqlx::query_as::<_, Address>(
        r#"
                SELECT *
                FROM address
                WHERE address.deleted_at IS NULL
                    AND address.id = $1
            "#,
    )
    .bind(id)
    .fetch_one(&mut *executor)
    .await?;

    let country = get_country(&mut *executor, &address.country_code).await?;

    let created_by = users_repository::get(&mut *executor, address.created_by_id).await?;

    Ok(AddressFull::from((address, country, created_by)))
}

pub async fn get_full_vec(
    executor: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<AddressFull>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }

    let addresses = sqlx::query_as::<_, Address>(
        r#"
        SELECT *
        FROM address
        WHERE address.deleted_at IS NULL
            AND address.id = ANY($1)
    "#,
    )
    .bind(ids)
    .fetch_all(&mut *executor)
    .await?;

    let countries = get_country_vec(
        &mut *executor,
        &addresses
            .iter()
            .map(|v| v.country_code.as_str())
            .collect::<Vec<&str>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.code.clone(), v))
    .collect::<HashMap<String, Country>>();

    let users = users_repository::get_vec_archive(
        &mut *executor,
        &addresses
            .iter()
            .map(|v| v.created_by_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut addresses_full = vec![];

    for address in addresses {
        let country = countries
            .get(&address.country_code)
            .ok_or(RepositoryError::InvalidState(
                "country with given code was not loaded",
            ))?
            .clone();
        let created_by = users
            .get(&address.created_by_id)
            .ok_or(RepositoryError::InvalidState(
                "user with given id was not loaded",
            ))?
            .clone();

        addresses_full.push(AddressFull::from((address, country, created_by)));
    }

    Ok(addresses_full)
}

pub async fn get_country(
    executor: &mut sqlx::PgConnection,
    country_code: &str,
) -> RepositoryResult<Country> {
    Ok(sqlx::query_as::<_, Country>(
        r#"
            SELECT *
            FROM countries
            WHERE code = $1
        "#,
    )
    .bind(country_code)
    .fetch_one(executor)
    .await?)
}

pub async fn get_country_vec(
    executor: &mut sqlx::PgConnection,
    country_codes: &[&str],
) -> RepositoryResult<Vec<Country>> {
    Ok(sqlx::query_as::<_, Country>(
        r#"
            SELECT *
            FROM countries
            WHERE code = ANY($1)
        "#,
    )
    .bind(country_codes)
    .fetch_all(executor)
    .await?)
}
