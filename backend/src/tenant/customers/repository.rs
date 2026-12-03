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

use crate::common::dto::PaginatorMeta;
use crate::common::error::{RepositoryError, RepositoryResult};
use crate::common::model::SelectOption;
use crate::common::query_parser::ResourceQuery;
use crate::tenant::address::model::AddressFull;
use crate::tenant::address::repository as address_repository;
use crate::tenant::customers::dto::user_input::CustomerUserInput;
use crate::tenant::customers::model::{Customer, CustomerFull};
use crate::tenant::customers::types::customer::{CustomerFilterBy, CustomerOrderBy};
use crate::tenant::users::model::User;
use crate::tenant::users::repository as users_repository;
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};

use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait CustomersRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> RepositoryResult<Customer>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<CustomerFull>;
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<CustomerOrderBy, CustomerFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<CustomerFull>)>;
    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn insert(
        &self,
        customer_user_input: &CustomerUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Customer>;
    async fn update(
        &self,
        customer_user_input: &CustomerUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Customer>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl CustomersRepository for PgPool {
    async fn get(&self, id: Uuid) -> RepositoryResult<Customer> {
        let mut conn = self.acquire().await?;
        get(&mut *conn, id, false).await
    }

    async fn get_full(&self, id: Uuid) -> RepositoryResult<CustomerFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut *conn, id, false).await
    }

    async fn get_paged(
        &self,
        query_params: &ResourceQuery<CustomerOrderBy, CustomerFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<CustomerFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                // TODO: check pg_trgm
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM customers
                           WHERE deleted_at IS NULL
                               AND ($1::TEXT IS NULL OR customers.{filter_by}::TEXT ILIKE '%' || $1 || '%')"#
                )))
                .bind(value_unchecked)
                .fetch_one(&mut *conn)
                .await?
            }
            (_, _) => {
                sqlx::query_as("SELECT COUNT(*) FROM customers WHERE deleted_at IS NULL")
                    .fetch_one(&mut *conn)
                    .await?
            }
        };

        let order_by_clause = match (
            query_params.ordering().order_by(), // Security: ValueObject
            query_params.ordering().order(),    // Security: enum
        ) {
            (Some(order_by), Some(order)) => format!("ORDER BY customers.{order_by} {order}"),
            (_, _) => "ORDER BY customers.updated_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let customer_vec = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let sql = format!(
                    r#"
                        SELECT *
                        FROM customers
                        WHERE customers.deleted_at IS NULL
                            AND ($1::TEXT IS NULL OR customers.{filter_by}::TEXT ILIKE '%' || $1 || '%')
                        {order_by_clause}
                        LIMIT $2
                        OFFSET $3
                    "#
                );

                sqlx::query_as::<_, Customer>(AssertSqlSafe(sql))
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
            (_, _) => {
                let sql = format!(
                    r#"
                        SELECT *
                        FROM customers
                        WHERE customers.deleted_at IS NULL
                        {order_by_clause}
                        LIMIT $1
                        OFFSET $2
                        "#
                );

                sqlx::query_as::<_, Customer>(AssertSqlSafe(sql))
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
        };

        let mut addresses = {
            let mut address_ids = vec![];
            for customer in customer_vec.iter() {
                if let Some(billing_address) = customer.billing_address {
                    address_ids.push(billing_address);
                }
                if let Some(mailing_address) = customer.mailing_address {
                    address_ids.push(mailing_address);
                }
            }
            address_repository::get_full_vec(&mut *conn, &address_ids)
                .await?
                .into_iter()
                .map(|v| (v.id, v))
                .collect::<HashMap<Uuid, AddressFull>>()
        };

        let users = users_repository::get_vec_archive(
            &mut *conn,
            &customer_vec
                .iter()
                .map(|v| v.created_by_id)
                .collect::<Vec<Uuid>>(),
        )
        .await?
        .into_iter()
        .map(|v| (v.id, v))
        .collect::<HashMap<Uuid, User>>();

        let mut customer_full_vec = vec![];

        // NOTE: This part assumes every address is unique. If this no longer true modify this
        // to HashMap.get().clone() instead of HashMap.remove(). I started with remove because
        // that is cheaper to execute.
        for customer in customer_vec {
            let created_by = users
                .get(&customer.created_by_id)
                .ok_or(RepositoryError::UnexpectedMissingData("created_by"))?
                .clone();
            customer_full_vec.push(match (customer.billing_address, customer.mailing_address) {
                (None, None) => CustomerFull::from((customer, None, None, created_by)),
                (None, Some(mailing_address)) => CustomerFull::from((
                    customer,
                    None,
                    addresses.remove(&mailing_address),
                    created_by,
                )),
                (Some(billing_address), None) => CustomerFull::from((
                    customer,
                    addresses.remove(&billing_address),
                    None,
                    created_by,
                )),
                (Some(billing_address), Some(mailing_address)) => CustomerFull::from((
                    customer,
                    addresses.remove(&billing_address),
                    addresses.remove(&mailing_address),
                    created_by,
                )),
            });
        }

        Ok((
            PaginatorMeta {
                page: query_params.paging().page().unwrap_or(1).try_into()?,
                limit,
                total: total.0,
            },
            customer_full_vec,
        ))
    }

    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            "SELECT customers.id::VARCHAR as value, customers.name as title FROM customers WHERE deleted_at IS NULL ORDER BY name",
        )
            .fetch_all(self)
            .await?)
    }

    async fn insert(
        &self,
        customer_user_input: &CustomerUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Customer> {
        let mut tx = self.begin().await?;
        let contact_name = match &customer_user_input.contact_name {
            Some(v) => Some(v.as_str()?),
            None => None,
        };

        let billing_address = if let Some(billing_address) = &customer_user_input.billing_address {
            Some(address_repository::insert(&mut *tx, billing_address, sub).await?)
        } else {
            None
        };

        let mailing_address = if let Some(mailing_address) = &customer_user_input.mailing_address {
            Some(address_repository::insert(&mut *tx, mailing_address, sub).await?)
        } else {
            None
        };
        let customer = sqlx::query_as::<_, Customer>(
            r#"
                INSERT INTO customers (
                    name,
                    contact_name,
                    email,
                    phone_number,
                    status,
                    customer_type,
                    created_by_id,
                    billing_address,
                    mailing_address
                ) VALUES (
                    $1,
                    $2,
                    $3,
                    $4,
                    $5,
                    $6,
                    $7,
                    $8,
                    $9
                ) RETURNING *
            "#,
        )
        .bind(customer_user_input.name.as_str()?)
        .bind(contact_name)
        .bind(customer_user_input.email.as_str())
        .bind(customer_user_input.phone_number.as_str())
        .bind(customer_user_input.status.as_str()?)
        .bind(customer_user_input.customer_type.as_str()?)
        .bind(sub)
        .bind(billing_address.map(|v| v.id))
        .bind(mailing_address.map(|v| v.id))
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(customer)
    }

    async fn update(
        &self,
        customer_user_input: &CustomerUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Customer> {
        let id = customer_user_input
            .id
            .as_uuid()
            .ok_or_else(|| RepositoryError::InvalidInput("id".to_string()))?;
        let contact_name = match &customer_user_input.contact_name {
            Some(v) => Some(v.as_str()?),
            None => None,
        };

        let mut tx = self.begin().await?;

        let customer = get(&mut *tx, id, true).await?;

        let billing_address = match (
            customer.billing_address,
            &customer_user_input.billing_address,
        ) {
            (None, None) => None,
            (None, Some(address_user_input)) => {
                Some(address_repository::insert(&mut *tx, address_user_input, sub).await?)
            }
            (Some(current_address_id), None) => {
                address_repository::delete_by_id(&mut *tx, current_address_id).await?;
                None
            }
            (Some(current_address_id), Some(address_user_input)) => {
                if let Some(user_address_id) = address_user_input.id.as_uuid()
                    && user_address_id == current_address_id
                {
                    Some(address_repository::update(&mut *tx, address_user_input).await?)
                } else {
                    return Err(RepositoryError::InvalidState(
                        "unexpected billing_address id missmatch",
                    ));
                }
            }
        };

        let mailing_address = match (
            customer.mailing_address,
            &customer_user_input.mailing_address,
        ) {
            (None, None) => None,
            (None, Some(address_user_input)) => {
                Some(address_repository::insert(&mut *tx, address_user_input, sub).await?)
            }
            (Some(current_address_id), None) => {
                address_repository::delete_by_id(&mut *tx, current_address_id).await?;
                None
            }
            (Some(current_address_id), Some(address_user_input)) => {
                if let Some(user_address_id) = address_user_input.id.as_uuid()
                    && user_address_id == current_address_id
                {
                    Some(address_repository::update(&mut *tx, address_user_input).await?)
                } else {
                    return Err(RepositoryError::InvalidState(
                        "unexpected mailing_address id missmatch",
                    ));
                }
            }
        };

        let customer_updated = sqlx::query_as::<_, Customer>(
            r#"
            UPDATE customers
            SET name = $1,
                contact_name = $2,
                email = $3,
                phone_number = $4,
                status = $5,
                customer_type = $6,
                billing_address = $7,
                mailing_address = $8
            WHERE id = $9
                AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(customer_user_input.name.as_str()?)
        .bind(contact_name)
        .bind(customer_user_input.email.as_str())
        .bind(customer_user_input.phone_number.as_str())
        .bind(customer_user_input.status.as_str()?)
        .bind(customer_user_input.customer_type.as_str()?)
        .bind(billing_address.map(|v| v.id))
        .bind(mailing_address.map(|v| v.id))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(customer_updated)
    }

    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        sqlx::query(
            r#"
            UPDATE customers
            SET deleted_at = NOW()
            WHERE id = $1
                AND deleted_at IS NULL
            "#,
        )
        .bind(id)
        .execute(self)
        .await?;

        Ok(())
    }
}

pub async fn get(
    executor: &mut sqlx::PgConnection,
    id: Uuid,
    for_update: bool,
) -> RepositoryResult<Customer> {
    let for_update = match for_update {
        true => "FOR UPDATE OF owner_profile",
        false => "",
    }; // Safety: generated value
    Ok(sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        r#"
            SELECT *
            FROM customers
            WHERE customers.deleted_at IS NULL
                AND customers.id = $1
            {for_update}
        "#,
    )))
    .bind(id)
    .fetch_one(executor)
    .await?)
}

pub async fn get_archive(
    executor: &mut sqlx::PgConnection,
    id: Uuid,
    for_update: bool,
) -> RepositoryResult<Customer> {
    let for_update = match for_update {
        true => "FOR UPDATE OF owner_profile",
        false => "",
    }; // Safety: generated value
    Ok(sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        r#"
            SELECT *
            FROM customers
            WHERE customers.id = $1
            {for_update}
        "#,
    )))
    .bind(id)
    .fetch_one(executor)
    .await?)
}

pub async fn get_vec_archive(
    executor: &mut sqlx::PgConnection,
    ids: &[Uuid],
    for_update: bool,
) -> RepositoryResult<Vec<Customer>> {
    let for_update = match for_update {
        true => "FOR UPDATE OF owner_profile",
        false => "",
    }; // Safety: generated value
    Ok(sqlx::query_as::<_, Customer>(AssertSqlSafe(format!(
        r#"
            SELECT *
            FROM customers
            WHERE customers.id = ANY($1)
            {for_update}
        "#,
    )))
    .bind(ids)
    .fetch_all(executor)
    .await?)
}

pub async fn get_full(
    executor: &mut sqlx::PgConnection,
    id: Uuid,
    for_update: bool,
) -> RepositoryResult<CustomerFull> {
    let customer = get(&mut *executor, id, for_update).await?;

    let mut addresses = {
        let mut address_ids = vec![];
        if let Some(billing_address) = customer.billing_address {
            address_ids.push(billing_address);
        }
        if let Some(mailing_address) = customer.mailing_address {
            address_ids.push(mailing_address);
        }
        address_repository::get_full_vec(&mut *executor, &address_ids)
            .await?
            .into_iter()
            .map(|v| (v.id, v))
            .collect::<HashMap<_, _>>()
    };

    let created_by = users_repository::get(&mut *executor, customer.created_by_id).await?;

    Ok(match (customer.billing_address, customer.mailing_address) {
        (None, None) => CustomerFull::from((customer, None, None, created_by)),
        (None, Some(mailing_address)) => CustomerFull::from((
            customer,
            None,
            addresses.remove(&mailing_address),
            created_by,
        )),
        (Some(billing_address), None) => CustomerFull::from((
            customer,
            addresses.remove(&billing_address),
            None,
            created_by,
        )),
        (Some(billing_address), Some(mailing_address)) => CustomerFull::from((
            customer,
            addresses.remove(&billing_address),
            addresses.remove(&mailing_address),
            created_by,
        )),
    })
}

pub async fn get_full_vec_archive<'e, E>(
    executor: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<CustomerFull>> {
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let customer_vec = get_vec_archive(&mut *executor, ids, false).await?;

    let mut addresses = {
        let mut address_ids: Vec<Uuid> = vec![];
        for customer in &customer_vec {
            if let Some(billing_address) = customer.billing_address {
                address_ids.push(billing_address);
            }
            if let Some(mailing_address) = customer.mailing_address {
                address_ids.push(mailing_address);
            }
        }
        address_repository::get_full_vec(&mut *executor, &address_ids)
            .await?
            .into_iter()
            .map(|v| (v.id, v))
            .collect::<HashMap<_, _>>()
    };

    let users = users_repository::get_vec_archive(
        &mut *executor,
        &customer_vec
            .iter()
            .map(|v| v.created_by_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut customer_full_vec: Vec<CustomerFull> = vec![];

    // NOTE: This part assumes every address is unique. If this no longer true modify this
    // to HashMap.get().clone() instead of HashMap.remove(). I started with remove because
    // that is cheaper to execute.
    for customer in customer_vec {
        let created_by = users
            .get(&customer.created_by_id)
            .ok_or(RepositoryError::UnexpectedMissingData("created_by"))?
            .clone();
        customer_full_vec.push(match (customer.billing_address, customer.mailing_address) {
            (None, None) => CustomerFull::from((customer, None, None, created_by)),
            (None, Some(mailing_address)) => CustomerFull::from((
                customer,
                None,
                addresses.remove(&mailing_address),
                created_by,
            )),
            (Some(billing_address), None) => CustomerFull::from((
                customer,
                addresses.remove(&billing_address),
                None,
                created_by,
            )),
            (Some(billing_address), Some(mailing_address)) => CustomerFull::from((
                customer,
                addresses.remove(&billing_address),
                addresses.remove(&mailing_address),
                created_by,
            )),
        });
    }

    Ok(customer_full_vec)
}
