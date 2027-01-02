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

use crate::common::CommonBuilderError;
use crate::common::utils::thousand_separated_number_bigdecimal;
use crate::tenant::services::dto::print::ServicesFullPrint;
use crate::tenant::tasks::model::TaskFull;
use crate::tenant::taxes::dto::print::TaxPrint;
use crate::tenant::users::dto::print::UserPrint;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct TaskPrint {
    pub id: Uuid,
    pub worksheet: String,
    pub service: ServicesFullPrint,
    pub currency_code: String,
    pub quantity: Option<String>,
    pub net_unit_price: Option<String>,
    pub gross_unit_price: Option<String>,
    pub net_total_price: Option<String>,
    pub gross_total_price: Option<String>,
    pub tax: TaxPrint,
    pub created_by: UserPrint,
    pub status: String,
    pub priority: Option<String>,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub description: Option<String>,
}

impl From<(TaskFull, Tz)> for TaskPrint {
    fn from(
        (
            TaskFull {
                id,
                worksheet,
                service,
                currency,
                quantity,
                price,
                tax,
                created_by,
                status,
                priority,
                due_date,
                created_at,
                updated_at,
                deleted_at,
                description,
            },
            tz,
        ): (TaskFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        let currency_code = currency.code;
        let net_amount = quantity
            .as_ref()
            .zip(price.as_ref())
            .map(|(quantity, price)| quantity.abs() * price);
        let format_amount = |amount: &bigdecimal::BigDecimal| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(amount, 2)
            )
        };
        let net_total_price = net_amount.as_ref().map(&format_amount);
        let gross_total_price = net_amount
            .as_ref()
            .map(|amount| format_amount(&tax.gross_amount(amount)));
        let gross_unit_price = price
            .as_ref()
            .map(|amount| format_amount(&tax.gross_amount(amount)));
        let quantity = quantity.map(|v| {
            format!(
                "{} {}",
                thousand_separated_number_bigdecimal(&v, 2),
                service.unit_of_measure.unit_of_measure
            )
        });

        let net_unit_price = price.map(|v| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&v, 2)
            )
        });

        Self {
            id,
            worksheet: worksheet.display_id,
            service: (service, tz).into(),
            currency_code,
            quantity,
            net_unit_price,
            gross_unit_price,
            net_total_price,
            gross_total_price,
            tax: (tax, tz).into(),
            created_by: (created_by, tz).into(),
            status: Self::map_status(&status),
            priority: priority.map(|v| Self::map_priority(&v)),
            due_date: due_date
                .map(|v| v.with_timezone(&tz).format(&date_format_string).to_string()),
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
            description,
        }
    }
}

impl TaskPrint {
    fn map_status(status: &str) -> String {
        match status {
            "in_progress" => "Folyamatban",
            "waiting_for_check" => "Bevizsgálásra vár",
            "waiting_for_supply" => "Beszerzésre vár",
            "waiting_for_feedback" => "Visszajelzésre vár",
            "ready_for_customer_pickup" => "Átvehető",
            "closed" => "Lezárt",
            _ => "Ismeretlen státusz",
        }
        .to_string()
    }
    fn map_priority(priority: &str) -> String {
        match priority {
            "low" => "Alacsony",
            "normal" => "Normál",
            "high" => "Magas",
            _ => "",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::tasks::model::test_task_full_builder,
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn task_line_totals_include_applicable_tax() {
        let mut task = test_task_full_builder().build().unwrap();
        task.quantity = Some("2".parse().unwrap());
        task.price = Some("100".parse().unwrap());
        let print = TaskPrint::from((task.clone(), *TEST_TZ));
        assert_eq!(print.net_total_price.as_deref(), Some("200.00 HUF"));
        assert_eq!(print.gross_total_price.as_deref(), Some("254.00 HUF"));
        assert_eq!(print.net_unit_price.as_deref(), Some("100.00 HUF"));
        assert_eq!(print.gross_unit_price.as_deref(), Some("127.00 HUF"));
        let serialized = serde_json::to_value(&print).unwrap();
        assert_eq!(serialized["net_unit_price"], "100.00 HUF");
        assert!(serialized.get("price").is_none());
        assert!(
            serde_json::to_value(&print)
                .unwrap()
                .get("total_price")
                .is_none()
        );

        task.tax.is_rate_applicable = false;
        let print = TaskPrint::from((task.clone(), *TEST_TZ));
        assert_eq!(print.gross_total_price.as_deref(), Some("200.00 HUF"));
        assert_eq!(print.gross_unit_price.as_deref(), Some("100.00 HUF"));

        task.quantity = None;
        let print = TaskPrint::from((task.clone(), *TEST_TZ));
        assert_eq!(print.net_total_price, None);
        assert_eq!(print.gross_total_price, None);
        assert_eq!(print.gross_unit_price.as_deref(), Some("100.00 HUF"));
        task.price = None;
        let print = TaskPrint::from((task, *TEST_TZ));
        assert_eq!(print.net_unit_price, None);
        assert_eq!(print.gross_unit_price, None);
    }

    #[test]
    fn test_from() {
        let task = test_task_full_builder().build().unwrap();
        let TaskFull {
            id,
            worksheet,
            service,
            currency,
            quantity,
            price,
            tax,
            created_by,
            status,
            priority,
            description,
            ..
        } = task.clone();
        let print = TaskPrint::from((task, *TEST_TZ));

        let currency_code = currency.code;
        let gross_unit_price = price.as_ref().map(|amount| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&tax.gross_amount(amount), 2)
            )
        });
        let net_amount = quantity
            .as_ref()
            .zip(price.as_ref())
            .map(|(quantity, price)| quantity.abs() * price);
        let net_total_price = net_amount.as_ref().map(|amount| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(amount, 2)
            )
        });
        let gross_total_price = net_amount.as_ref().map(|amount| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&tax.gross_amount(amount), 2)
            )
        });
        let quantity = quantity.map(|v| {
            format!(
                "{} {}",
                thousand_separated_number_bigdecimal(&v, 2),
                service.unit_of_measure.unit_of_measure
            )
        });

        let net_unit_price = price.map(|v| {
            format!(
                "{} {currency_code}",
                thousand_separated_number_bigdecimal(&v, 2)
            )
        });
        let print_expected = TaskPrint {
            id,
            worksheet: worksheet.display_id,
            service: (service, *TEST_TZ).into(),
            currency_code,
            quantity,
            net_unit_price,
            gross_unit_price,
            net_total_price,
            gross_total_price,
            tax: (tax, *TEST_TZ).into(),
            created_by: (created_by, *TEST_TZ).into(),
            status: TaskPrint::map_status(&status),
            priority: priority.map(|v| TaskPrint::map_priority(&v)),
            due_date: Some(TEST_TIME_TZ.clone()),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
            description,
        };

        assert_eq!(print, print_expected);
    }
}
