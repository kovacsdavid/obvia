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
use crate::tenant::customers::dto::print::CustomerFullPrint;
use crate::tenant::handover_and_acceptance::model::HandoverAndAcceptanceFull;
use crate::tenant::owner_profile::dto::print::OwnerProfilePrint;
use crate::tenant::owner_profile::model::OwnerProfileFull;
use crate::tenant::users::dto::print::UserPrint;
use chrono_tz::Tz;
use derive_builder::Builder;
use serde::Serialize;
use uuid::Uuid;

#[derive(Clone, Serialize, PartialEq, Debug, Builder)]
#[builder(build_fn(error = "CommonBuilderError"))]
pub struct Print {
    id: Uuid,
    display_id: String,
    owner_profile: OwnerProfilePrint,
    customer: CustomerFullPrint,
    item: Option<String>,
    item_identifier_type: String,
    item_identifier_value: String,
    reported_issue: Option<String>,
    condition_at_receipt: Option<String>,
    included_accessories: Option<Vec<String>>,
    authorized_work: Option<String>,
    repair_limit: Option<String>,
    terms_version: Option<String>,
    accepted_by: UserPrint,
    received_at: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<(HandoverAndAcceptanceFull, OwnerProfileFull, Tz)> for Print {
    fn from(
        (
            HandoverAndAcceptanceFull {
                id,
                display_id,
                customer,
                item_make,
                item_model,
                item_identifier_type,
                item_identifier_value,
                reported_issue,
                condition_at_receipt,
                included_accessories,
                authorized_work,
                repair_limit,
                currency,
                terms_version,
                accepted_by,
                received_at,
                created_at,
                updated_at,
                deleted_at,
            },
            owner_profile,
            tz,
        ): (HandoverAndAcceptanceFull, OwnerProfileFull, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        // NOTE: on user_input validation if repair_limit is set currency_code should be required.
        let repair_limit = if let Some(repair_limit) = &repair_limit
            && let Some(currency) = &currency
        {
            Some(format!(
                "{} {}",
                thousand_separated_number_bigdecimal(repair_limit, 2),
                currency.code
            ))
        } else {
            None
        };

        let item = if let (Some(item_make), Some(item_model)) = (&item_make, &item_model) {
            Some(format!("{} {}", item_make.name, item_model.name))
        } else {
            item_make.as_ref().map(|v| v.name.to_string())
        };

        Self {
            id,
            display_id,
            owner_profile: (owner_profile, tz).into(),
            customer: (customer, tz).into(),
            item,
            item_identifier_type: item_identifier_type.name,
            item_identifier_value,
            reported_issue,
            condition_at_receipt,
            included_accessories,
            authorized_work,
            repair_limit,
            terms_version,
            accepted_by: (accepted_by, tz).into(),
            received_at: received_at
                .with_timezone(&tz)
                .format(&date_format_string)
                .to_string(),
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
        }
    }
}

impl Print {
    pub fn id(&self) -> Uuid {
        self.id
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::{
            handover_and_acceptance::model::test_handover_and_acceptance_full_builder,
            owner_profile::model::test_owner_profile_full_builder,
        },
    };

    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_handover_and_acceptance_full() {
        let handover_and_acceptance_full =
            test_handover_and_acceptance_full_builder().build().unwrap();
        let HandoverAndAcceptanceFull {
            id,
            display_id,
            customer,
            item_make,
            item_model,
            item_identifier_value,
            reported_issue,
            condition_at_receipt,
            included_accessories,
            authorized_work,
            repair_limit,
            terms_version,
            accepted_by,
            currency,
            ..
        } = handover_and_acceptance_full.clone();
        let owner_profile = test_owner_profile_full_builder().build().unwrap();
        let print = Print::from((
            handover_and_acceptance_full.clone(),
            owner_profile.clone(),
            *TEST_TZ,
        ));
        let item = Some(format!(
            "{} {}",
            item_make.unwrap().name,
            item_model.unwrap().name
        ));
        let repair_limit = Some(format!(
            "{} {}",
            thousand_separated_number_bigdecimal(&repair_limit.unwrap(), 2),
            currency.unwrap().code
        ));
        let expected_print = Print {
            id,
            display_id,
            owner_profile: (owner_profile, *TEST_TZ).into(),
            customer: (customer, *TEST_TZ).into(),
            item,
            item_identifier_type: handover_and_acceptance_full.item_identifier_type.name,
            item_identifier_value,
            reported_issue,
            condition_at_receipt,
            included_accessories,
            authorized_work,
            repair_limit,
            terms_version,
            accepted_by: (accepted_by, *TEST_TZ).into(),
            received_at: TEST_TIME_TZ.clone(),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
        };

        assert_eq!(print, expected_print);
    }
}
