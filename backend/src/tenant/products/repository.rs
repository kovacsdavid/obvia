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
use crate::tenant::products::dto::user_input::ProductUserInput;
use crate::tenant::products::model::{Product, ProductFull, UnitOfMeasure};
use crate::tenant::products::types::product::{ProductFilterBy, ProductOrderBy};
use crate::tenant::users::model::User;
use crate::tenant::users::repository as users_repository;
use async_trait::async_trait;
#[cfg(test)]
use mockall::automock;
use sqlx::{AssertSqlSafe, PgPool};
use std::collections::HashMap;
use uuid::Uuid;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait ProductsRepository: Send + Sync {
    async fn get(&self, id: Uuid) -> RepositoryResult<Product>;
    async fn get_full(&self, id: Uuid) -> RepositoryResult<ProductFull>;
    async fn get_full_vec(&self, ids: &[Uuid]) -> RepositoryResult<Vec<ProductFull>>;
    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<ProductOrderBy, ProductFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<ProductFull>)>;
    async fn insert(
        &self,
        product_user_input: &ProductUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Product>;
    async fn update(
        &self,
        product_user_input: &ProductUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Product>;
    async fn insert_unit_of_measure(
        &self,
        unit_of_measure: &str,
        sub: Uuid,
    ) -> RepositoryResult<UnitOfMeasure>;
    async fn get_units_of_measure_select_list(&self) -> RepositoryResult<Vec<SelectOption>>;
    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()>;
}

#[async_trait]
impl ProductsRepository for PgPool {
    async fn get(&self, id: Uuid) -> RepositoryResult<Product> {
        let mut conn = self.acquire().await?;
        get(&mut *conn, id).await
    }

    async fn get_full(&self, id: Uuid) -> RepositoryResult<ProductFull> {
        let mut conn = self.acquire().await?;
        get_full(&mut *conn, id).await
    }
    async fn get_full_vec(&self, ids: &[Uuid]) -> RepositoryResult<Vec<ProductFull>> {
        let mut conn = self.acquire().await?;
        get_full_vec(&mut *conn, &ids).await
    }
    async fn get_select_list_items(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            "SELECT products.id::VARCHAR as value, products.name as title FROM products WHERE deleted_at IS NULL ORDER BY name",
        )
        .fetch_all(self)
        .await?)
    }
    async fn get_paged(
        &self,
        query_params: &ResourceQuery<ProductOrderBy, ProductFilterBy>,
    ) -> RepositoryResult<(PaginatorMeta, Vec<ProductFull>)> {
        let mut conn = self.acquire().await?;
        let total: (i64,) = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                sqlx::query_as(AssertSqlSafe(format!(
                    r#"SELECT COUNT(*) FROM products
                        WHERE deleted_at IS NULL
                            AND ($1::TEXT IS NULL OR products.{filter_by}::TEXT ILIKE '%' || $1 || '%')"#
                )))
                .bind(value_unchecked)
                .fetch_one(&mut *conn)
                .await?
            }
            (_, _) => {
                sqlx::query_as("SELECT COUNT(*) FROM products WHERE deleted_at IS NULL")
                    .fetch_one(&mut *conn)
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
                    _ => format!("products.{order_by}"),
                };
                format!("ORDER BY {order_by} {order}")
            }
            (_, _) => "ORDER BY products.updated_at DESC".to_string(),
        };

        let limit = i32::try_from(query_params.paging().limit().unwrap_or(25))?;

        let product_vec = match (
            query_params.filtering().filter_by(), // Security: ValueObject
            query_params.filtering().value_unchecked(), // Security: bind
        ) {
            (Some(filter_by), Some(value_unchecked)) => {
                let sql = format!(
                    r#"
                    SELECT *
                    FROM products
                    WHERE products.deleted_at IS NULL
                        AND ($1::TEXT IS NULL OR products.{filter_by}::TEXT ILIKE '%' || $1 || '%')
                    {order_by_clause}
                    LIMIT $2
                    OFFSET $3
                    "#
                );

                sqlx::query_as::<_, Product>(AssertSqlSafe(sql))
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
                    FROM products
                    WHERE products.deleted_at IS NULL
                    {order_by_clause}
                    LIMIT $1
                    OFFSET $2
                    "#
                );

                sqlx::query_as::<_, Product>(AssertSqlSafe(sql))
                    .bind(limit)
                    .bind(i32::try_from(query_params.paging().offset().unwrap_or(0))?)
                    .fetch_all(&mut *conn)
                    .await?
            }
        };

        Ok((
            PaginatorMeta {
                page: query_params.paging().page().unwrap_or(1).try_into()?,
                limit,
                total: total.0,
            },
            load_related_vec(&mut conn, product_vec).await?,
        ))
    }

    async fn insert(
        &self,
        product_user_input: &ProductUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Product> {
        let mut tx = self.begin().await?;

        let unit_of_measure_id = match &product_user_input.unit_of_measure_id {
            Some(v) => Some(v.as_uuid()?),
            None => {
                if let Some(new_unit_of_measure) = &product_user_input.new_unit_of_measure {
                    Some(
                        insert_unit_of_measure(
                            &mut *tx,
                            new_unit_of_measure.as_str()?,
                            "products",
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

        let product = sqlx::query_as::<_, Product>(
            "
            INSERT INTO products (
                name,
                description,
                unit_of_measure_id,
                status,
                created_by_id
            )
            VALUES (
                $1,
                $2,
                $3,
                $4,
                $5
            ) RETURNING *",
        )
        .bind(product_user_input.name.as_str()?)
        .bind(product_user_input.description.as_str())
        .bind(unit_of_measure_id)
        .bind(product_user_input.status.as_str()?)
        .bind(sub)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(product)
    }

    async fn update(
        &self,
        product_user_input: &ProductUserInput,
        sub: Uuid,
    ) -> RepositoryResult<Product> {
        let id = product_user_input
            .id
            .as_uuid()
            .ok_or_else(|| RepositoryError::InvalidInput("id".to_string()))?;

        let mut tx = self.begin().await?;

        let unit_of_measure_id = match &product_user_input.unit_of_measure_id {
            Some(v) => Some(v.as_uuid()?),
            None => {
                if let Some(new_unit_of_measure) = &product_user_input.new_unit_of_measure {
                    Some(
                        insert_unit_of_measure(
                            &mut *tx,
                            new_unit_of_measure.as_str()?,
                            "products",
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

        let product = sqlx::query_as::<_, Product>(
            r#"
            UPDATE products
            SET name = $1,
                description = $2,
                unit_of_measure_id = $3,
                status = $4
            WHERE id = $5
                AND deleted_at IS NULL
            RETURNING *
            "#,
        )
        .bind(product_user_input.name.as_str()?)
        .bind(product_user_input.description.as_str())
        .bind(unit_of_measure_id)
        .bind(product_user_input.status.as_str()?)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(product)
    }

    async fn insert_unit_of_measure(
        &self,
        unit_of_measure: &str,
        sub: Uuid,
    ) -> RepositoryResult<UnitOfMeasure> {
        let mut conn = self.acquire().await?;
        insert_unit_of_measure(&mut *conn, unit_of_measure, "products", sub).await
    }

    async fn get_units_of_measure_select_list(&self) -> RepositoryResult<Vec<SelectOption>> {
        Ok(sqlx::query_as::<_, SelectOption>(
            "
            SELECT units_of_measure.id::VARCHAR as value, units_of_measure.unit_of_measure as title
            FROM units_of_measure
            WHERE deleted_at IS NULL
                AND module = 'products'
            ORDER BY unit_of_measure
            ",
        )
        .fetch_all(self)
        .await?)
    }

    async fn delete_by_id(&self, id: Uuid) -> RepositoryResult<()> {
        sqlx::query(
            r#"
            UPDATE products 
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

pub async fn get(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<Product> {
    Ok(sqlx::query_as::<_, Product>(
        r#"
            SELECT *
            FROM products
            WHERE products.deleted_at IS NULL
                AND products.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn get_vec(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<Product>> {
    Ok(sqlx::query_as::<_, Product>(
        r#"
            SELECT *
            FROM products
            WHERE products.deleted_at IS NULL
                AND products.id = ANY($1)
        "#,
    )
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

pub async fn get_vec_archive(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<Product>> {
    Ok(sqlx::query_as::<_, Product>(
        r#"
            SELECT *
            FROM products
            WHERE products.id = ANY($1)
        "#,
    )
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

pub async fn get_archive(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<Product> {
    Ok(sqlx::query_as::<_, Product>(
        r#"
            SELECT *
            FROM products
            WHERE products.id = $1
        "#,
    )
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn get_full(conn: &mut sqlx::PgConnection, id: Uuid) -> RepositoryResult<ProductFull> {
    let product = get(&mut *conn, id).await?;
    load_related(conn, product).await
}

pub async fn get_full_vec(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<ProductFull>> {
    let product_vec = get_vec(&mut *conn, ids).await?;
    load_related_vec(conn, product_vec).await
}

pub async fn get_full_archive(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<ProductFull> {
    let product = get(&mut *conn, id).await?;
    load_related(conn, product).await
}

pub async fn get_full_vec_archive(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<ProductFull>> {
    let product_vec = get_vec_archive(&mut *conn, ids).await?;
    load_related_vec(conn, product_vec).await
}

pub async fn load_related(
    conn: &mut sqlx::PgConnection,
    product: Product,
) -> RepositoryResult<ProductFull> {
    let unit_of_measure =
        get_unit_of_measure_archive(&mut *conn, product.unit_of_measure_id).await?;
    let created_by = users_repository::get_archive(&mut *conn, product.created_by_id).await?;

    Ok(ProductFull::from((product, unit_of_measure, created_by)))
}

pub async fn load_related_vec(
    conn: &mut sqlx::PgConnection,
    products: Vec<Product>,
) -> RepositoryResult<Vec<ProductFull>> {
    let unit_of_measure_map = get_unit_of_measure_vec_archive(
        &mut *conn,
        &products
            .iter()
            .map(|v| v.unit_of_measure_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, UnitOfMeasure>>();

    let user_map = users_repository::get_vec_archive(
        &mut *conn,
        &products
            .iter()
            .map(|v| v.created_by_id)
            .collect::<Vec<Uuid>>(),
    )
    .await?
    .into_iter()
    .map(|v| (v.id, v))
    .collect::<HashMap<Uuid, User>>();

    let mut product_full_vec = vec![];

    for product in products {
        let unit_of_measure = unit_of_measure_map
            .get(&product.unit_of_measure_id)
            .ok_or(RepositoryError::UnexpectedMissingData("unit_of_measure"))?
            .clone();
        let created_by = user_map
            .get(&product.created_by_id)
            .ok_or(RepositoryError::UnexpectedMissingData("created_by"))?
            .clone();

        product_full_vec.push(ProductFull::from((product, unit_of_measure, created_by)));
    }

    Ok(product_full_vec)
}

pub async fn get_unit_of_measure_archive(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
) -> RepositoryResult<UnitOfMeasure> {
    Ok(sqlx::query_as::<_, UnitOfMeasure>(
        r#"
        SELECT *
        FROM units_of_measure
        WHERE id = $1
    "#,
    )
    .bind(id)
    .fetch_one(conn)
    .await?)
}

pub async fn get_unit_of_measure_vec_archive(
    conn: &mut sqlx::PgConnection,
    ids: &[Uuid],
) -> RepositoryResult<Vec<UnitOfMeasure>> {
    Ok(sqlx::query_as::<_, UnitOfMeasure>(
        r#"
        SELECT *
        FROM units_of_measure
        WHERE id = ANY($1)
    "#,
    )
    .bind(ids)
    .fetch_all(conn)
    .await?)
}

pub async fn insert_unit_of_measure(
    conn: &mut sqlx::PgConnection,
    unit_of_measure: &str,
    module: &str,
    sub: Uuid,
) -> RepositoryResult<UnitOfMeasure> {
    Ok(sqlx::query_as::<_, UnitOfMeasure>(
        "INSERT INTO units_of_measure(unit_of_measure, module, created_by_id)
             VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(unit_of_measure.trim())
    .bind(module)
    .bind(sub)
    .fetch_one(conn)
    .await?)
}
