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

use chrono_tz::Tz;
use serde::Serialize;
use uuid::Uuid;

use crate::tenant::users::model::User;

#[derive(Clone, Serialize, PartialEq, Debug)]
pub struct UserPrint {
    pub id: Uuid,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone: Option<String>,
    pub status: String,
    pub profile_picture_url: Option<String>,
    pub locale: String,
    pub invited_by: Option<Uuid>,
    pub email_verified_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl From<(User, Tz)> for UserPrint {
    fn from(
        (
            User {
                id,
                email,
                first_name,
                last_name,
                phone,
                status,
                profile_picture_url,
                locale,
                invited_by,
                email_verified_at,
                created_at,
                updated_at,
                deleted_at,
            },
            tz,
        ): (User, Tz),
    ) -> Self {
        let date_format_string = format!("%Y. %m. %d. %H:%M:%S ({tz})");
        Self {
            id,
            email,
            first_name,
            last_name,
            phone,
            status: Self::map_status(&status),
            profile_picture_url,
            locale,
            invited_by,
            email_verified_at: email_verified_at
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
        }
    }
}

impl UserPrint {
    fn map_status(status: &str) -> String {
        match status {
            "active" => "Aktív",
            "pending" => "Elfogadásra vár",
            "unchecked_email" => "Nem megerősített e-mail",
            "inactive" => "Inaktív",
            _ => "Ismeretlen státusz",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        common::{TEST_TIME_TZ, TEST_TZ},
        tenant::users::model::tests::test_user_builder,
    };

    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_from_user() {
        let user = test_user_builder().build().unwrap();
        let user_print = UserPrint::from((user.clone(), *TEST_TZ));
        let User {
            id,
            email,
            first_name,
            last_name,
            phone,
            profile_picture_url,
            locale,
            invited_by,
            ..
        } = user;
        let user_print_expected = UserPrint {
            id,
            email,
            first_name,
            last_name,
            phone,
            status: "Aktív".to_string(),
            profile_picture_url,
            locale,
            invited_by,
            email_verified_at: Some(TEST_TIME_TZ.clone()),
            created_at: TEST_TIME_TZ.clone(),
            updated_at: TEST_TIME_TZ.clone(),
            deleted_at: None,
        };

        assert_eq!(user_print, user_print_expected);
    }
}
