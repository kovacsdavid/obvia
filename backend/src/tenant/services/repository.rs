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
use crate::common::error::{RepositoryError, RepositoryResult};
use crate::common::model::SelectOption;
use crate::common::query_parser::ResourceQuery;
use crate::tenant::products::model::UnitOfMeasure;
use crate::tenant::products::repository::insert_unit_of_measure;
use crate::tenant::services::dto::user_input::ServiceUserInput;
use crate::tenant::services::model::{Service, ServiceResolved};
use crate::tenant::services::types::service::{ServiceFilterBy, ServiceOrderBy};
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait ServicesRepository: Send + Sync + 'static {
    async fn get_by_id(&self, id: Uuid) -> RepositoryResult<Service>;
    async fn get_resolved_by_id(&self, id: Uuid) -> RepositoryResult<ServiceResolved>;
    async fn get_resolved_by_ids(&self, ids: Vec<Uuid>) -> RepositoryResult<Vec<ServiceResolved>>;
    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<ServiceOrderBy, ServiceFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<ServiceResolved>)>;
    async fn insert(
        &self,
        service_user_input: &ServiceUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Service>;
    async fn update(
        &self,
        service_user_input: &ServiceUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Service>;
    async fn insert_unit_of_measure(
        &self,
        unit_of_measure: &str,
        sub: Uuid,
    ) -> RepositoryResult<UnitOfMeasure>;
    async fn get_units_of_measure_select_list(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl ServicesRepository for PgPool {
    async fn get_by_id(&self, id: Uuid) -> RepositoryResult<Service> {
        let service = sqlx::query_as::<_, Service>(
            r#"SELECT * FROM services WHERE id = $1 AND deleted_at IS NULL"#,
        )
        .bind(id)
        .fetch_one(self)
        .await?;
        Ok(service)
    }

    async fn get_resolved_by_id(&self, id: Uuid) -> RepositoryResult<ServiceResolved> {
        let service = sqlx::query_as::<_, ServiceResolved>(
            r#"
            SELECT
                services.id,
                services.name,
                services.description,
                services.default_price,
                services.default_tax_id,
                taxes.description as default_tax,
                services.currency_code,
                currencies.code as currency,
                services.status,
                services.created_by_id,
                users.last_name || ' ' || users.first_name as created_by,
                services.created_at,
                services.updated_at,
                services.deleted_at,
                services.unit_of_measure_id,
                units_of_measure.unit_of_measure as unit_of_measure
            FROM services
            LEFT JOIN users ON services.created_by_id = users.id
            LEFT JOIN taxes ON services.default_tax_id = taxes.id
            LEFT JOIN currencies ON services.currency_code = currencies.code
            LEFT JOIN units_of_measure ON services.unit_of_measure_id = units_of_measure.id
            WHERE services.id = $1 AND services.deleted_at IS NULL
            "#,
        )
        .bind(id)
        .fetch_one(self)
        .await?;
        Ok(service)
    }
    async fn get_resolved_by_ids(&self, ids: Vec<Uuid>) -> RepositoryResult<Vec<ServiceResolved>> {
        let service = sqlx::query_as::<_, ServiceResolved>(
            r#"
            SELECT
                services.id,
                services.name,
                services.description,
                services.default_price,
                services.default_tax_id,
                taxes.description as default_tax,
                services.currency_code,
                currencies.code as currency,
                services.status,
                services.created_by_id,
                users.last_name || ' ' || users.first_name as created_by,
                services.created_at,
                services.updated_at,
                services.deleted_at,
                services.unit_of_measure_id,
                units_of_measure.unit_of_measure as unit_of_measure
            FROM services
            LEFT JOIN users ON services.created_by_id = users.id
            LEFT JOIN taxes ON services.default_tax_id = taxes.id
            LEFT JOIN currencies ON services.currency_code = currencies.code
            LEFT JOIN units_of_measure ON services.unit_of_measure_id = units_of_measure.id
            WHERE services.id = ANY($1) AND services.deleted_at IS NULL
            "#,
        )
        .bind(ids)
        .fetch_all(self)
        .await?;
        Ok(service)
    }

    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            r#"
            SELECT
                services.id::VARCHAR as value,
                services.name as title
                FROM services
                WHERE deleted_at IS NULL
                ORDER BY services.description
                "#,
        )
        .fetch_all(self)
        .await?)
    }

    async fn get_paged(
        &self,
        query_params: &ResourceQuery<ServiceOrderBy, ServiceFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<ServiceResolved>)> {
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM services
                        WHERE deleted_at IS NULL
                            AND ($1::TEXT IS NULL OR services.{filter_by}::TEXT ILIKE '%' || $1 || '%')"#
                )))
                .bind(value_unchecked)
                .fetch_one(self)
                .await?
            }
            (_, _) => {
                sqlx::query_as("SELECT COUNT(*) FROM services WHERE deleted_at IS NULL")
                    .fetch_one(self)
                    .await?
            }
        };

        let order_by_clause = match (
            query_params.ordering().order_by(), // Security: ValueObject
            query_params.ordering().order(),    // Security: enum
        ) {
            (Some(order_by), Some(order)) => {
                let order_by = match order_by.as_str() {
                    "unit_of_measure" => format!("units_of_measure.{order_by}"),
                    _ => format!("services.{order_by}"),
                };
                format!("ORDER BY {order_by} {order}")
            }
            (_, _) => "ORDER BY services.updated_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let services = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let sql = format!(
                    r#"
                    SELECT
                        services.id,
                        services.name,
                        services.description,
                        services.default_price,
                        services.default_tax_id,
                        taxes.description as default_tax,
                        services.currency_code,
                        currencies.code as currency,
                        services.status,
                        services.created_by_id,
                        users.last_name || ' ' || users.first_name as created_by,
                        services.created_at,
                        services.updated_at,
                        services.deleted_at,
                        services.unit_of_measure_id,
                        units_of_measure.unit_of_measure as unit_of_measure
                    FROM services 
                    LEFT JOIN users ON services.created_by_id = users.id
                    LEFT JOIN taxes ON services.default_tax_id = taxes.id
                    LEFT JOIN currencies ON services.currency_code = currencies.code
                    LEFT JOIN units_of_measure ON services.unit_of_measure_id = units_of_measure.id
                    WHERE services.deleted_at IS NULL
                        AND ($1::TEXT IS NULL OR services.{filter_by}::TEXT ILIKE '%' || $1 || '%')
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, ServiceResolved>(AssertSqlSafe(sql))
                    .bind(value_unchecked)
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(self)
                    .await?
            }
            (_, _) => {
                let sql = format!(
                    r#"
                    SELECT
                        services.id,
                        services.name,
                        services.description,
                        services.default_price,
                        services.default_tax_id,
                        taxes.description as default_tax,
                        services.currency_code,
                        currencies.code as currency,
                        services.status,
                        services.created_by_id,
                        users.last_name || ' ' || users.first_name as created_by,
                        services.created_at,
                        services.updated_at,
                        services.deleted_at,
                        services.unit_of_measure_id,
                        units_of_measure.unit_of_measure as unit_of_measure
                    FROM services 
                    LEFT JOIN users ON services.created_by_id = users.id
                    LEFT JOIN taxes ON services.default_tax_id = taxes.id
                    LEFT JOIN currencies ON services.currency_code = currencies.code
                    LEFT JOIN units_of_measure ON services.unit_of_measure_id = units_of_measure.id
                    WHERE services.deleted_at IS NULL
                    {order_by_clause}
                    LIMIT $1
                    OFFSET $2
                    "#
                );

                sqlx::query_as::<_, ServiceResolved>(AssertSqlSafe(sql))
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(self)
                    .await?
            }
        };

        Ok((
            PaginatorMeta {
                page: query_params.paging().page().unwrap_or(1).try_into()?,
                limit,
                total: total.0,
            },
            services,
        ))
    }

    async fn insert(
        &self,
        service_user_input: &ServiceUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Service> {
        let mut tx = self.begin().await?;

        let unit_of_measure_id = match &service_user_input.unit_of_measure_id {
            Some(v) => Some(v.as_uuid()?),
            None => {
                if let Some(new_unit_of_measure) = &service_user_input.new_unit_of_measure {
                    Some(
                        insert_unit_of_measure(
                            &mut *tx,
                            new_unit_of_measure.as_str()?,
                            "services",
                            sub,
                        )
                        .await?
                        .id,
                    )
                } else {
                    return Err(RepositoryError::Custom(
                        "unit_of_measure can not be null".to_string(),
                    ));
                }
            }
        };

        let service = sqlx::query_as::<_, Service>(
            r#"
            INSERT INTO services (
                name,
                description,
                default_price,
                default_tax_id,
                currency_code,
                status,
                created_by_id,
                unit_of_measure_id
            )
            VALUES (
                $1,
                $2,
                $3,
                $4,
                $5,
                $6,
                $7,
                $8
            )
            RETURNING *
            "#,
        )
        .bind(service_user_input.name.as_str()?)
        .bind(service_user_input.description.as_str())
        .bind(service_user_input.default_price.as_f64())
        .bind(service_user_input.default_tax_id.as_uuid())
        .bind(service_user_input.currency_code.as_str())
        .bind(service_user_input.status.as_str()?)
        .bind(sub)
        .bind(unit_of_measure_id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(service)
    }

    async fn update(
        &self,
        service_user_input: &ServiceUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Service> {
        let id = service_user_input
            .id
            .as_uuid()
            .ok_or_else(|| RepositoryError::InvalidInput("id".to_string()))?;

        let mut tx = self.begin().await?;

        let unit_of_measure_id = match &service_user_input.unit_of_measure_id {
            Some(v) => Some(v.as_uuid()?),
            None => {
                if let Some(new_unit_of_measure) = &service_user_input.new_unit_of_measure {
                    Some(
                        insert_unit_of_measure(
                            &mut *tx,
                            new_unit_of_measure.as_str()?,
                            "services",
                            sub,
                        )
                        .await?
                        .id,
                    )
                } else {
                    return Err(RepositoryError::Custom(
                        "unit_of_measure can not be null".to_string(),
                    ));
                }
            }
        };

        let service = sqlx::query_as::<_, Service>(
            r#"
            UPDATE services
            SET name = $1,
                description = $2,
                default_price = $3,
                default_tax_id = $4,
                currency_code = $5,
                status = $6,
                unit_of_measure_id = $7
            WHERE id = $8 AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(service_user_input.name.as_str()?)
        .bind(service_user_input.description.as_str())
        .bind(service_user_input.default_price.as_f64())
        .bind(service_user_input.default_tax_id.as_uuid())
        .bind(service_user_input.currency_code.as_str())
        .bind(service_user_input.status.as_str()?)
        .bind(unit_of_measure_id)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(service)
    }

    async fn insert_unit_of_measure(
        &self,
        unit_of_measure: &str,
        sub: Uuid,
    ) -> RepositoryResult<UnitOfMeasure> {
        insert_unit_of_measure(self, unit_of_measure, "tasks", sub).await
    }

    async fn get_units_of_measure_select_list(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            "
            SELECT units_of_measure.id::VARCHAR as value, units_of_measure.unit_of_measure as title
            FROM units_of_measure
            WHERE deleted_at IS NULL
                AND module = 'services'
            ORDER BY unit_of_measure
            ",
        )
        .fetch_all(self)
        .await?)
    }

    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        sqlx::query(
            r#"
            UPDATE services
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
