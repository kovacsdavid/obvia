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
    common::{CommonBuilderError, utils::thousand_separated_number_bigdecimal},
    tenant::{
        inventory_movements::{
            dto::print::InventoryMovementsFullPrint, model::InventoryMovementFull,
        },
        owner_profile::{dto::print::OwnerProfilePrint, model::OwnerProfileFull},
        tasks::model::TaskFull,
        users::dto::print::UserPrint,
        worksheets::model::WorksheetFull,
    },
};
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

use crate::tenant::{customers::dto::print::CustomerFullPrint, tasks::dto::print::TaskPrint};

#[derive(Debug, Error, PartialEq)]
pub enum WorksheetPrintError {
    #[error("Az anyagköltségek és a szolgáltatások csak egy fajta pénznemben adhatók meg")]
    CurrencyCodeError,
}

pub type WorksheetPrintResult = Result<WorksheetPrint, WorksheetPrintError>;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct WorksheetPrint {
    pub id: Uuid,
    pub display_id: String,
    pub description: Option<String>,
    pub customer: CustomerFullPrint,
    pub owner_profile: OwnerProfilePrint,
    pub created_by: UserPrint,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub net_material_cost: String,
    pub gross_material_cost: String,
    pub net_work_cost: String,
    pub gross_work_cost: String,
    pub net_total: String,
    pub gross_total: String,
    pub tasks: Vec<TaskPrint>,
    pub materials: Vec<InventoryMovementsFullPrint>,
}

impl
    TryFrom<(
        WorksheetFull,
        Vec<TaskFull>,
        Vec<InventoryMovementFull>,
        OwnerProfileFull,
        Tz,
    )> for WorksheetPrint
{
    type Error = WorksheetPrintError;

    fn try_from(
        (
            WorksheetFull {
                id,
                display_id,
                description,
                customer,
                created_by,
                status,
                created_at,
                updated_at,
                deleted_at,
                net_material_cost,
                gross_material_cost,
                net_work_cost,
                gross_work_cost,
            },
            tasks,
            materials,
            owner_profile,
            tz,
        ): (
            WorksheetFull,
            Vec<TaskFull>,
            Vec<InventoryMovementFull>,
            OwnerProfileFull,
            Tz,
        ),
    ) -> Result<Self, Self::Error> {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        let net_total = &net_material_cost + &net_work_cost;
        let gross_total = &gross_material_cost + &gross_work_cost;

        let currency_code = if !tasks.is_empty() {
            &tasks[0].currency.code
        } else if !materials.is_empty() {
            &materials[0].inventory.currency.code
        } else {
            "N/A"
        };

        for task in &tasks {
            if task.currency.code != currency_code {
                return Err(WorksheetPrintError::CurrencyCodeError);
            }
        }

        for material in &materials {
            if material.inventory.currency.code != currency_code {
                return Err(WorksheetPrintError::CurrencyCodeError);
            }
        }

        let net_material_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&net_material_cost, 2)
        );
        let gross_material_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&gross_material_cost, 2)
        );
        let net_work_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&net_work_cost, 2)
        );
        let gross_work_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&gross_work_cost, 2)
        );

        let net_total = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&net_total, 2)
        );
        let gross_total = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&gross_total, 2)
        );

        Ok(Self {
            id,
            display_id,
            description,
            customer: (customer, tz).into(),
            owner_profile: (owner_profile, tz).into(),
            created_by: (created_by, tz).into(),
            status: Self::map_status(&status),
            created_at: created_at
                .with_timezone(&tz)
                .format(&date_format_string)
                .to_string(),
            updated_at: updated_at
                .with_timezone(&tz)
                .format(&date_format_string)
                .to_string(),
            deleted_at: deleted_at
                .map(|v| v.with_timezone(&tz).format(&date_format_string).to_string()),
            net_material_cost,
            gross_material_cost,
            net_work_cost,
            gross_work_cost,
            net_total,
            gross_total,
            tasks: tasks
                .into_iter()
                .map(|v| (v, tz).into())
                .collect::<Vec<TaskPrint>>(),
            materials: materials
                .into_iter()
                .map(|v| (v, tz).into())
                .collect::<Vec<InventoryMovementsFullPrint>>(),
        })
    }
}

impl WorksheetPrint {
    fn map_status(status: &str) -> String {
        match status {
            "open" => "Nyitott",
            "closed" => "Lezárt",
            _ => "Ismeretlen státusz!",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::{
            currencies::model::Currency, inventory::model::tests::test_inventory_full_builder,
            inventory_movements::model::tests::test_inventory_movement_full_builder,
            owner_profile::model::tests::test_owner_profile_full_builder,
            products::model::tests::test_product_full_builder,
            services::model::tests::test_service_full_builder,
            tasks::model::tests::test_task_full_builder,
            warehouses::model::tests::test_warehouse_full_builder,
            worksheets::model::tests::test_worksheet_full_builder,
        },
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_try_from() {
        let worksheet_full = test_worksheet_full_builder().build().unwrap();
        let WorksheetFull {
            id,
            display_id,
            description,
            customer,
            created_by,
            status,
            net_material_cost,
            gross_material_cost,
            net_work_cost,
            gross_work_cost,
            ..
        } = worksheet_full.clone();

        let owner_profile_full = test_owner_profile_full_builder().build().unwrap();

        let tasks = vec![
            test_task_full_builder()
                .service(
                    test_service_full_builder()
                        .name("Test service 1".to_string())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
            test_task_full_builder()
                .service(
                    test_service_full_builder()
                        .name("Test service 2".to_string())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
            test_task_full_builder()
                .service(
                    test_service_full_builder()
                        .name("Test service 3".to_string())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ];

        let materials = vec![
            test_inventory_movement_full_builder()
                .inventory(
                    test_inventory_full_builder()
                        .product(
                            test_product_full_builder()
                                .name("Test product 1".to_string())
                                .build()
                                .unwrap(),
                        )
                        .warehouse(test_warehouse_full_builder().build().unwrap())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
            test_inventory_movement_full_builder()
                .inventory(
                    test_inventory_full_builder()
                        .product(
                            test_product_full_builder()
                                .name("Test product 1".to_string())
                                .build()
                                .unwrap(),
                        )
                        .warehouse(test_warehouse_full_builder().build().unwrap())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ];

        let print = WorksheetPrint::try_from((
            worksheet_full,
            tasks.clone(),
            materials.clone(),
            owner_profile_full.clone(),
            *TEST_TZ,
        ))
        .unwrap();

        let currency_code = if !tasks.is_empty() {
            &tasks[0].currency.code
        } else if !materials.is_empty() {
            &materials[0].inventory.currency.code
        } else {
            "N/A"
        };

        let net_total = &net_material_cost + &net_work_cost;
        let gross_total = &gross_material_cost + &gross_work_cost;

        let net_material_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&net_material_cost, 2)
        );
        let gross_material_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&gross_material_cost, 2)
        );
        let net_work_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&net_work_cost, 2)
        );
        let gross_work_cost = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&gross_work_cost, 2)
        );

        let net_total = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&net_total, 2)
        );
        let gross_total = format!(
            "{} {currency_code}",
            thousand_separated_number_bigdecimal(&gross_total, 2)
        );

        let print_expected = WorksheetPrint {
            id,
            display_id,
            description,
            customer: (customer, *TEST_TZ).into(),
            owner_profile: (owner_profile_full, *TEST_TZ).into(),
            created_by: (created_by, *TEST_TZ).into(),
            status: WorksheetPrint::map_status(&status),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
            net_material_cost,
            gross_material_cost,
            net_work_cost,
            gross_work_cost,
            net_total,
            gross_total,
            tasks: tasks.into_iter().map(|v| (v, *TEST_TZ).into()).collect(),
            materials: materials
                .into_iter()
                .map(|v| (v, *TEST_TZ).into())
                .collect(),
        };

        assert_eq!(print, print_expected);
    }

    #[test]
    fn test_try_from_currency_error() {
        let worksheet_full = test_worksheet_full_builder().build().unwrap();
        let WorksheetFull {
            id,
            display_id,
            description,
            customer,
            created_by,
            status,
            net_material_cost,
            gross_material_cost,
            net_work_cost,
            gross_work_cost,
            ..
        } = worksheet_full.clone();

        let owner_profile_full = test_owner_profile_full_builder().build().unwrap();

        let tasks = vec![
            test_task_full_builder()
                .service(
                    test_service_full_builder()
                        .name("Test service 1".to_string())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
            test_task_full_builder()
                .service(
                    test_service_full_builder()
                        .name("Test service 2".to_string())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
            test_task_full_builder()
                .service(
                    test_service_full_builder()
                        .name("Test service 3".to_string())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ];

        let materials = vec![
            test_inventory_movement_full_builder()
                .inventory(
                    test_inventory_full_builder()
                        .product(
                            test_product_full_builder()
                                .name("Test product 1".to_string())
                                .build()
                                .unwrap(),
                        )
                        .warehouse(test_warehouse_full_builder().build().unwrap())
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
            test_inventory_movement_full_builder()
                .inventory(
                    test_inventory_full_builder()
                        .product(
                            test_product_full_builder()
                                .name("Test product 1".to_string())
                                .build()
                                .unwrap(),
                        )
                        .warehouse(test_warehouse_full_builder().build().unwrap())
                        .currency(Currency {
                            code: "EUR".to_string(),
                            number: 978.to_string(),
                            name: "Euro".to_string(),
                        })
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ];

        let print = WorksheetPrint::try_from((
            worksheet_full,
            tasks.clone(),
            materials.clone(),
            owner_profile_full.clone(),
            *TEST_TZ,
        ));

        assert_eq!(WorksheetPrintError::CurrencyCodeError, print.unwrap_err());
    }
}
