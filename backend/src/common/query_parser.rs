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

#![allow(dead_code)]
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::json;
use std::{fmt::Display, str::FromStr};
use thiserror::Error;
use tracing::Level;

use crate::common::{
    error::v2::{AppError, AppErrorVisibility},
    value_object::*,
};

#[derive(Error, Debug, PartialEq)]
pub enum ResourceQueryError {
    #[error("{0}")]
    InvalidInput(&'static str),

    #[error("Unexpected QueryError: {0}")]
    Custom(String),
}

impl From<ValueObjectError> for ResourceQueryError {
    fn from(value: ValueObjectError) -> Self {
        match value {
            ValueObjectError::InvalidInput(e) => ResourceQueryError::InvalidInput(e),
            _ => ResourceQueryError::Custom(value.to_string()),
        }
    }
}

impl From<ResourceQueryError> for AppError {
    fn from(value: ResourceQueryError) -> Self {
        match value {
            ResourceQueryError::InvalidInput(_) => (
                Level::ERROR,
                StatusCode::INTERNAL_SERVER_ERROR,
                AppErrorVisibility::Internal,
                json!({"message": value.to_string()}),
            )
                .into(),
            ResourceQueryError::Custom(_) => (
                Level::ERROR,
                StatusCode::INTERNAL_SERVER_ERROR,
                AppErrorVisibility::Internal,
                json!({"message": value.to_string()}),
            )
                .into(),
        }
    }
}

#[derive(PartialEq, Debug)]
pub enum Order {
    Ascending,
    Descending,
}

impl FromStr for Order {
    type Err = ResourceQueryError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "asc" => Order::Ascending,
            "desc" => Order::Descending,
            _ => return Err(ResourceQueryError::InvalidInput("ordering")),
        })
    }
}

impl Display for Order {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            Self::Ascending => "asc",
            Self::Descending => "desc",
        };

        write!(f, "{str}")
    }
}

#[derive(PartialEq, Debug, Default)]
pub struct Ordering<O>
where
    O: ValueObjectData<DataType = String>,
{
    order_by: ValueObjectOptional<O>,
    order: Option<Order>,
}

impl<O> Ordering<O>
where
    O: ValueObjectData<DataType = String>,
{
    pub fn order_by(&self) -> Option<String> {
        self.order_by.as_str().map(|v| v.to_owned())
    }
    pub fn order(&self) -> &Option<Order> {
        &self.order
    }
}

impl<T> FromStr for Ordering<T>
where
    T: ValueObjectData<DataType = String>,
{
    type Err = ResourceQueryError;
    fn from_str(s: &str) -> Result<Ordering<T>, Self::Err> {
        let collection: Vec<String> = s
            .replace("ordering:", "")
            .split("-")
            .map(|v| v.to_string())
            .collect();
        let order = collection.last().and_then(|v| Order::from_str(v).ok());
        if order.is_some() {
            Ok(Ordering {
                order_by: collection[0..collection.len() - 1]
                    .join("-")
                    .parse::<ValueObjectOptional<T>>()?,
                order,
            })
        } else {
            Ok(Ordering {
                order_by: "".parse::<ValueObjectOptional<T>>()?,
                order: None,
            })
        }
    }
}

#[derive(PartialEq, Debug, Default)]
pub struct Paging {
    page: Option<u64>,
    limit: Option<u64>,
}

impl Paging {
    pub fn page(&self) -> Option<u64> {
        self.page
    }
    pub fn limit(&self) -> Option<u64> {
        self.limit
    }
    pub fn offset(&self) -> Option<u64> {
        Some((self.page? - 1) * self.limit?)
    }
}

impl FromStr for Paging {
    type Err = ResourceQueryError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let collection: Vec<String> = s
            .replace("paging:", "")
            .split("-")
            .map(|v| v.to_string())
            .collect();
        if collection.len() == 2 {
            let page = collection[0]
                .parse::<u64>()
                .map_err(|_| ResourceQueryError::InvalidInput("paging"))?;
            let limit = collection[1]
                .parse::<u64>()
                .map_err(|_| ResourceQueryError::InvalidInput("paging"))?;
            Ok(Self {
                page: Some(page),
                limit: Some(limit),
            })
        } else {
            Ok(Self {
                page: None,
                limit: None,
            })
        }
    }
}

#[derive(PartialEq, Debug)]
pub struct Filtering<F>
where
    F: ValueObjectData<DataType = String>,
{
    filter_by: ValueObjectOptional<F>,
    value: Option<String>,
}

impl<F> Filtering<F>
where
    F: ValueObjectData<DataType = String>,
{
    // Secruity: ValueObject
    pub fn filter_by(&self) -> Option<&str> {
        self.filter_by.as_str()
    }
    // Secruity: Unchecked user input! You can only use this in bind queries!
    pub fn value_unchecked(&self) -> Option<&str> {
        self.value.as_deref()
    }
}

impl<F> FromStr for Filtering<F>
where
    F: ValueObjectData<DataType = String>,
{
    type Err = ResourceQueryError;
    fn from_str(s: &str) -> Result<Filtering<F>, Self::Err> {
        let collection: Vec<String> = s
            .replace("filtering:", "")
            .split("-")
            .map(|v| v.to_string())
            .collect();

        let filter_by = collection[0].parse::<ValueObjectOptional<F>>()?;
        if filter_by.is_present() {
            let value = Some(collection[1..].join("-").replace("|", ""));
            Ok(Filtering { filter_by, value })
        } else {
            Ok(Filtering {
                filter_by: "".parse::<ValueObjectOptional<F>>()?,
                value: None,
            })
        }
    }
}

fn extract_field<'a>(s: &'a str, field: &str) -> &'a str {
    if let Some(start) = s.find(field) {
        let rest = &s[start..];

        let mut inside_pipes = false;
        let mut end = rest.len();

        for (i, c) in rest.char_indices() {
            match c {
                '|' => inside_pipes = !inside_pipes,
                ' ' if !inside_pipes && i > 0 => {
                    end = i;
                    break;
                }
                _ => {}
            }
        }
        &rest[..end]
    } else {
        ""
    }
}

#[derive(PartialEq, Debug)]
pub struct ResourceQuery<O, F>
where
    O: ValueObjectData<DataType = String>,
    F: ValueObjectData<DataType = String>,
{
    ordering: Ordering<O>,
    paging: Paging,
    filtering: Filtering<F>,
}

impl<O, F> ResourceQuery<O, F>
where
    O: ValueObjectData<DataType = String>,
    F: ValueObjectData<DataType = String>,
{
    pub fn ordering(&self) -> &Ordering<O> {
        &self.ordering
    }
    pub fn paging(&self) -> &Paging {
        &self.paging
    }
    pub fn filtering(&self) -> &Filtering<F> {
        &self.filtering
    }
}

impl<O, F> FromStr for ResourceQuery<O, F>
where
    O: ValueObjectData<DataType = String>,
    F: ValueObjectData<DataType = String>,
{
    type Err = ResourceQueryError;
    fn from_str(s: &str) -> Result<ResourceQuery<O, F>, Self::Err> {
        Ok(ResourceQuery {
            ordering: Ordering::from_str(extract_field(s, "ordering:"))?,
            paging: Paging::from_str(extract_field(s, "paging:"))?,
            filtering: Filtering::from_str(extract_field(s, "filtering:"))?,
        })
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct CommonRawQuery {
    q: Option<String>,
}

impl CommonRawQuery {
    pub fn q(&self) -> &str {
        match &self.q {
            Some(v) => v,
            None => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[derive(Debug, PartialEq, Clone)]
    pub struct TestOrderBy(String);

    impl ValueObjectData for TestOrderBy {
        type DataType = String;

        fn new(data: &str) -> ValueObjectResult<Option<Self>> {
            let data_trim = data.trim();
            if !data_trim.is_empty() {
                Ok(Some(Self(data_trim.to_owned())))
            } else {
                Ok(None)
            }
        }
        fn validate(&self) -> Result<(), ValueObjectError> {
            match self.0.as_str() {
                "test" | "name" | "type-with-dash" => Ok(()),
                _ => Err(ValueObjectError::InvalidInput("Hibás sorrend formátum")),
            }
        }

        fn get_data(&self) -> &Self::DataType {
            &self.0
        }
    }

    impl Display for TestOrderBy {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    impl FromStr for TestOrderBy {
        type Err = ValueObjectError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            Ok(Self(s.to_string()))
        }
    }

    #[derive(Debug, PartialEq, Clone)]
    pub struct TestFilterBy(String);

    impl ValueObjectData for TestFilterBy {
        type DataType = String;

        fn new(data: &str) -> ValueObjectResult<Option<Self>> {
            let data_trim = data.trim();
            if !data_trim.is_empty() {
                Ok(Some(Self(data_trim.to_owned())))
            } else {
                Ok(None)
            }
        }
        fn validate(&self) -> Result<(), ValueObjectError> {
            match self.0.as_str() {
                "test" | "type" => Ok(()),
                _ => Err(ValueObjectError::InvalidInput("Hibás sorrend formátum")),
            }
        }

        fn get_data(&self) -> &Self::DataType {
            &self.0
        }
    }

    impl Display for TestFilterBy {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    impl FromStr for TestFilterBy {
        type Err = ValueObjectError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            Ok(Self(s.to_string()))
        }
    }

    impl<O, F> ResourceQuery<O, F>
    where
        O: ValueObjectData<DataType = String> + FromStr<Err = ValueObjectError>,
        F: ValueObjectData<DataType = String> + FromStr<Err = ValueObjectError>,
    {
        pub fn new(ordering: Ordering<O>, paging: Paging, filtering: Filtering<F>) -> Self {
            Self {
                ordering,
                paging,
                filtering,
            }
        }
    }

    impl<O> Ordering<O>
    where
        O: ValueObjectData<DataType = String> + FromStr<Err = ValueObjectError>,
    {
        pub fn new(field: ValueObjectOptional<O>, value: Option<Order>) -> Self {
            Self {
                order_by: field,
                order: value,
            }
        }
    }

    impl Paging {
        pub fn new(page: Option<u64>, limit: Option<u64>) -> Self {
            Self { page, limit }
        }
    }

    impl<T> Filtering<T>
    where
        T: ValueObjectData<DataType = String> + FromStr<Err = ValueObjectError>,
    {
        pub fn new(
            filter_by: ValueObjectOptional<T>, // Secruity: ValueObject
            value: Option<String>,             // Secruity: You can use this only in bind queries!
        ) -> Self {
            Self { filter_by, value }
        }
    }

    #[test]
    fn test_query_from_str() {
        let test_str = "ordering:test-asc paging:1-25 filtering:test-|warehouse 1|";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();
        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "test".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                Some(Order::Ascending),
            ),
            Paging::new(Some(1), Some(25)),
            Filtering::new(
                "test".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                Some("warehouse 1".to_string()),
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_query_from_str_different_data() {
        let test_str = "ordering:name-desc paging:3-30 filtering:type-|some type|";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();
        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "name".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                Some(Order::Descending),
            ),
            Paging::new(Some(3), Some(30)),
            Filtering::new(
                "type".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                Some("some type".to_string()),
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_query_from_str_different_order() {
        let test_str = "filtering:type-|some type| paging:3-30 ordering:name-desc";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();
        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "name".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                Some(Order::Descending),
            ),
            Paging::new(Some(3), Some(30)),
            Filtering::new(
                "type".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                Some("some type".to_string()),
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_query_from_str_trailing_spaces() {
        let test_str = "     filtering:type-|some type| paging:3-30 ordering:name-desc    ";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();
        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "name".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                Some(Order::Descending),
            ),
            Paging::new(Some(3), Some(30)),
            Filtering::new(
                "type".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                Some("some type".to_string()),
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_query_from_str_defaults() {
        let test_str = "";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();

        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                None,
            ),
            Paging::new(None, None),
            Filtering::new(
                "".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                None,
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_query_from_str_partial_1() {
        let test_str = "ordering:name-desc";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();

        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "name".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                Some(Order::Descending),
            ),
            Paging::new(None, None),
            Filtering::new(
                "".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                None,
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_query_from_str_partial_2() {
        let test_str = "paging:3-30";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();

        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                None,
            ),
            Paging::new(Some(3), Some(30)),
            Filtering::new(
                "".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                None,
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_query_from_str_partial_3() {
        let test_str = "filtering:type-|some type|";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();

        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "".parse::<ValueObjectOptional<TestOrderBy>>().unwrap(),
                None,
            ),
            Paging::new(None, None),
            Filtering::new(
                "type".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                Some("some type".to_string()),
            ),
        );
        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_filtering_can_handle_dashes() {
        let test_str = "filtering:type-|KD-ML-2026-1|";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();

        let query_constructed = ResourceQuery::new(
            Ordering::new("".parse().unwrap(), None),
            Paging::new(None, None),
            Filtering::new("type".parse().unwrap(), Some("KD-ML-2026-1".to_string())),
        );

        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    #[ignore]
    fn test_filtering_can_handle_strangely_placed_pipes() {
        // TODO: it would be nice to handle pipes nicely too
        let test_str = "filtering:type-||||some type ||||";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();

        let query_constructed = ResourceQuery::new(
            Ordering::new("".parse().unwrap(), None),
            Paging::new(None, None),
            Filtering::new(
                "type".parse().unwrap(),
                Some("|||some type |||".to_string()),
            ),
        );

        assert_eq!(query_from_str, query_constructed);
    }

    #[test]
    fn test_ordering_can_handle_dashes() {
        let test_str = "ordering:type-with-dash-desc";
        let query_from_str =
            ResourceQuery::<TestOrderBy, TestFilterBy>::from_str(test_str).unwrap();

        let query_constructed = ResourceQuery::new(
            Ordering::new(
                "type-with-dash"
                    .parse::<ValueObjectOptional<TestOrderBy>>()
                    .unwrap(),
                Some(Order::Descending),
            ),
            Paging::new(None, None),
            Filtering::new(
                "".parse::<ValueObjectOptional<TestFilterBy>>().unwrap(),
                None,
            ),
        );

        assert_eq!(query_from_str, query_constructed);
    }
}
