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

use super::dto::{claims::Claims, login::UserPublic};
use crate::common::AppStateInterface;
use crate::manager::auth::dto::register::{ForgottenPasswordRequest, NewPasswordRequest};
use crate::{common::error::RepositoryError, manager::auth::model::ForgottenPassword};
use crate::{
    common::service::{BaseService, BaseServiceError},
    manager::{auth::dto::claims::ClaimsError, users::model::UserModelError},
};
use crate::{
    common::value_object::ValueObjectError,
    manager::{
        auth::{dto::register::ResendEmailValidationRequest, model::EmailVerification},
        users::model::User,
    },
};
use crate::{
    common::{
        error::v2::{AppError, AppErrorVisibility},
        extractors::ClientContext,
    },
    manager::auth::{
        dto::{login::LoginRequest, register::RegisterRequest},
        model::{AccountEventStatus, AccountEventType},
    },
};
use anyhow::Result;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use chrono::{Duration, Utc};
use chrono_tz::Tz;
use handlebars::Handlebars;
use jsonwebtoken::{EncodingKey, Header, encode};
use lettre::{
    Message,
    address::AddressError,
    message::{Mailbox, header::ContentType},
};
use rand::RngExt;
use serde_json::json;
use thiserror::Error;
use time::Duration as TimeDuration;
use tokio::time::{Duration as TokioDuration, sleep};
use tracing::Level;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AuthServiceError {
    #[error("Repository error: {0}")]
    Repository(#[from] RepositoryError),

    #[error("Hibás e-mail cím vagy jelszó")]
    UserNotFound,

    #[error("A megadott e-mail cím már foglalt!")]
    UserExists,

    #[error("A rendszer jelenleg zárt béta állapotban van. Látogass vissza később!")]
    UserInactive,

    #[error("Hibás e-mail cím vagy jelszó")]
    InvalidPassword,

    #[error("Hibás e-mail megerősítő hivatkozás")]
    InvalidEmailValidationToken,

    #[error("A megerősítő e-mail újraküldése sikertelen")]
    EmailValidationResend,

    #[error("Hash error: {0}")]
    Hash(String),

    #[error("Token generation: {0}")]
    Token(String),

    #[error("RefreshTokenError: {0}")]
    RefreshTokenError(String),

    #[error("RefreshCookieError: {0}")]
    RefreshCookieError(&'static str),

    #[error("MailTransport error: {0}")]
    MailTransport(String),

    #[error("Nincs jogosultságod az erőforrás használatához")]
    Unauthorized,

    #[error("Túl sok próbálkozás történt. Próbáld újra {0} perc múlva!")]
    TooManyAttempts(i64),

    #[error("totp-required")]
    MfaRequired,

    #[error("Hibás kétlépcsős azonosító kód!")]
    MfaInvalid,

    #[error("Hibás elfelejtett jelszó hivatkozás!")]
    InvalidForgottenPasswordToken,

    #[error("Unexpected ValueObjectError: {0}")]
    UnexpectedValueObjectError(#[from] ValueObjectError),

    #[error("UserModelError: {0}")]
    UserModelError(#[from] UserModelError),

    #[error("ClaimsError: {0}")]
    ClaimsError(#[from] ClaimsError),
}

impl From<BaseServiceError> for AuthServiceError {
    fn from(value: BaseServiceError) -> Self {
        match value {
            BaseServiceError::Unauthorized => AuthServiceError::Unauthorized,
        }
    }
}

impl From<AuthServiceError> for AppError {
    fn from(value: AuthServiceError) -> Self {
        match value {
            AuthServiceError::UserNotFound
            | AuthServiceError::InvalidPassword
            | AuthServiceError::UserInactive
            | AuthServiceError::EmailValidationResend
            | AuthServiceError::InvalidEmailValidationToken
            | AuthServiceError::Unauthorized
            | AuthServiceError::TooManyAttempts(_)
            | AuthServiceError::MfaRequired
            | AuthServiceError::MfaInvalid
            | AuthServiceError::InvalidForgottenPasswordToken => (
                Level::DEBUG,
                StatusCode::UNAUTHORIZED,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            AuthServiceError::UserExists => (
                Level::DEBUG,
                StatusCode::CONFLICT,
                AppErrorVisibility::UserFacing,
                json!({"message": value.to_string()}),
            )
                .into(),
            _ => (
                Level::ERROR,
                StatusCode::INTERNAL_SERVER_ERROR,
                AppErrorVisibility::Internal,
                json!({"message": value.to_string()}),
            )
                .into(),
        }
    }
}

pub type AuthServiceResult<T> = Result<T, AuthServiceError>;

pub trait AuthService {
    fn try_login(
        &self,
        payload: &LoginRequest,
        client_context: &ClientContext,
    ) -> impl Future<Output = AuthServiceResult<(String, Claims, String, Claims, UserPublic)>> + Send;
    fn refresh(
        &self,
        jar: CookieJar,
        client_context: &ClientContext,
    ) -> impl Future<Output = AuthServiceResult<(String, Claims, String, Claims, UserPublic)>> + Send;
    fn logout(
        &self,
        jar: CookieJar,
        client_context: &ClientContext,
    ) -> impl Future<Output = AuthServiceResult<()>> + Send;
    fn try_register(
        &self,
        payload: &RegisterRequest,
    ) -> impl Future<Output = AuthServiceResult<()>> + Send;
    fn verify_email(&self, token: &str) -> impl Future<Output = AuthServiceResult<()>> + Send;
    fn resend_email_verification(
        &self,
        payload: ResendEmailValidationRequest,
    ) -> impl Future<Output = AuthServiceResult<()>> + Send;
    fn forgotten_password(
        &self,
        payload: ForgottenPasswordRequest,
        client_context: &ClientContext,
    ) -> impl Future<Output = AuthServiceResult<()>> + Send;
    fn new_password(
        &self,
        payload: NewPasswordRequest,
        client_context: &ClientContext,
    ) -> impl Future<Output = AuthServiceResult<()>> + Send;
}

impl<T> AuthService for BaseService<T>
where
    T: AppStateInterface,
{
    async fn try_login(
        &self,
        payload: &LoginRequest,
        client_context: &ClientContext,
    ) -> AuthServiceResult<(String, Claims, String, Claims, UserPublic)> {
        rate_limit_by_event_status(
            60,
            10,
            self.app_state(),
            Some(payload.email.clone()),
            client_context,
            AccountEventStatus::Failure,
            AccountEventType::Login,
        )
        .await?;

        let user = match self
            .app_state()
            .auth_repo()
            .get_user_by_email(&payload.email)
            .await
        {
            Ok(user) => user,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        None,
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Failure,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::UserNotFound);
            }
        };

        if !user.is_active() {
            self.app_state()
                .auth_repo()
                .insert_account_event_log(
                    Some(user.id),
                    Some(payload.email.clone()),
                    AccountEventType::Login,
                    AccountEventStatus::Failure,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    Some(json!({
                        "error": "Inactive user".to_string()
                    })),
                )
                .await?;
            return Err(AuthServiceError::UserInactive);
        }

        let parsed_hash = match PasswordHash::new(&user.password_hash) {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Hash(e.to_string()));
            }
        };

        match Argon2::default().verify_password(payload.password.as_bytes(), &parsed_hash) {
            Ok(_) => (),
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Failure,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::InvalidPassword);
            }
        };

        if user.is_mfa_enabled() {
            match &payload.otp {
                Some(v) => {
                    match user.check_mfa_token(v) {
                        Ok(_) => (),
                        Err(e) => {
                            self.app_state()
                                .auth_repo()
                                .insert_account_event_log(
                                    Some(user.id),
                                    Some(payload.email.clone()),
                                    AccountEventType::Login,
                                    AccountEventStatus::Failure,
                                    Some(client_context.ip),
                                    client_context.user_agent.clone(),
                                    Some(json!({
                                        "error": e.to_string()
                                    })),
                                )
                                .await?;
                            return Err(AuthServiceError::MfaInvalid);
                        }
                    };
                }
                None => return Err(AuthServiceError::MfaRequired),
            }
        }

        let active_user_tenant = match self
            .app_state()
            .auth_repo()
            .get_user_active_tenant(user.id)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(e.into());
            }
        };

        let active_tenant_id = match active_user_tenant {
            None => None,
            Some(user_tenant) => Some(user_tenant.tenant_id),
        };

        let (access_token, access_token_claims) = match gen_jwt(
            user.id,
            self.app_state().config().auth().jwt_issuer().to_string(),
            format!("{}-api", self.app_state().config().auth().jwt_audience()),
            match gen_exp(
                self.app_state()
                    .config()
                    .auth()
                    .access_token_expiration_mins(),
            ) {
                Ok(v) => v,
                Err(e) => {
                    self.app_state()
                        .auth_repo()
                        .insert_account_event_log(
                            Some(user.id),
                            Some(payload.email.clone()),
                            AccountEventType::Login,
                            AccountEventStatus::Error,
                            Some(client_context.ip),
                            client_context.user_agent.clone(),
                            Some(json!({
                                "error": e.to_string()
                            })),
                        )
                        .await?;
                    return Err(e);
                }
            },
            user.locale.clone(),
            user.timezone()?,
            active_tenant_id,
            self.app_state().config().auth().jwt_secret().as_bytes(),
            None,
        ) {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Token(e.to_string()));
            }
        };

        let (refresh_token, refresh_token_claims) = match gen_jwt(
            user.id,
            self.app_state().config().auth().jwt_issuer().to_string(),
            format!("{}-auth", self.app_state().config().auth().jwt_audience()),
            match gen_exp(
                self.app_state()
                    .config()
                    .auth()
                    .refresh_token_expiration_mins(),
            ) {
                Ok(v) => v,
                Err(e) => {
                    self.app_state()
                        .auth_repo()
                        .insert_account_event_log(
                            Some(user.id),
                            Some(payload.email.clone()),
                            AccountEventType::Login,
                            AccountEventStatus::Error,
                            Some(client_context.ip),
                            client_context.user_agent.clone(),
                            Some(json!({
                                "error": e.to_string()
                            })),
                        )
                        .await?;
                    return Err(e);
                }
            },
            user.locale.clone(),
            user.timezone()?,
            active_tenant_id,
            self.app_state().config().auth().jwt_secret().as_bytes(),
            Some(Uuid::now_v7()),
        ) {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Token(e.to_string()));
            }
        };

        match self
            .app_state()
            .auth_repo()
            .insert_refresh_token(&refresh_token_claims)
            .await
        {
            Ok(_) => (),
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(e.into());
            }
        };

        match self
            .app_state()
            .auth_repo()
            .update_user_last_login_at(user.id)
            .await
        {
            Ok(_) => (),
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(payload.email.clone()),
                        AccountEventType::Login,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(e.into());
            }
        };

        let _ = self
            .app_state()
            .auth_repo()
            .insert_account_event_log(
                Some(user.id),
                Some(payload.email.clone()),
                AccountEventType::Login,
                AccountEventStatus::Success,
                Some(client_context.ip),
                client_context.user_agent.clone(),
                None,
            )
            .await?;

        Ok((
            access_token,
            access_token_claims,
            refresh_token,
            refresh_token_claims,
            user.into(),
        ))
    }

    async fn refresh(
        &self,
        jar: CookieJar,
        client_context: &ClientContext,
    ) -> AuthServiceResult<(String, Claims, String, Claims, UserPublic)> {
        let current_refresh_token = jar
            .get("refresh_token")
            .ok_or_else(|| AuthServiceError::Unauthorized)?
            .value_trimmed()
            .to_string();
        let current_refresh_token_claims = match Claims::try_from((
            current_refresh_token.as_str(),
            self.app_state().config().auth().jwt_secret().as_bytes(),
            self.app_state().config().auth().jwt_issuer(),
            format!("{}-auth", self.app_state().config().auth().jwt_audience()).as_str(),
        )) {
            Ok(v) => v,
            Err(e) => {
                match Claims::dangerous_from_token_allow_expired(
                    &current_refresh_token,
                    self.app_state().config().auth().jwt_secret().as_bytes(),
                    self.app_state().config().auth().jwt_issuer(),
                    &format!("{}-auth", self.app_state().config().auth().jwt_audience()),
                ) {
                    Ok(dangerous_claims) => {
                        self.app_state()
                            .auth_repo()
                            .insert_account_event_log(
                                Some(dangerous_claims.sub()),
                                Some(dangerous_claims.sub().to_string()),
                                AccountEventType::Refresh,
                                AccountEventStatus::Blocked,
                                Some(client_context.ip),
                                client_context.user_agent.clone(),
                                Some(json!({
                                    "error": e.to_string()
                                })),
                            )
                            .await?;
                    }
                    Err(_) => {
                        self.app_state()
                            .auth_repo()
                            .insert_account_event_log(
                                None,
                                None,
                                AccountEventType::Refresh,
                                AccountEventStatus::Blocked,
                                Some(client_context.ip),
                                client_context.user_agent.clone(),
                                Some(json!({
                                    "error": e.to_string()
                                })),
                            )
                            .await?;
                    }
                };
                return Err(AuthServiceError::Unauthorized);
            }
        };

        let user = match self
            .app_state()
            .auth_repo()
            .get_user_by_id(current_refresh_token_claims.sub())
            .await
        {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(current_refresh_token_claims.sub()),
                        Some(current_refresh_token_claims.sub().to_string()),
                        AccountEventType::Refresh,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Unauthorized);
            }
        };

        if !user.is_active() {
            match self
                .app_state()
                .auth_repo()
                .revoke_refresh_tokens_by_user_id(current_refresh_token_claims.sub())
                .await
            {
                Ok(_) => (),
                Err(e) => {
                    self.app_state()
                        .auth_repo()
                        .insert_account_event_log(
                            Some(user.id),
                            Some(user.email),
                            AccountEventType::Refresh,
                            AccountEventStatus::Error,
                            Some(client_context.ip),
                            client_context.user_agent.clone(),
                            Some(json!({
                                "error": e.to_string()
                            })),
                        )
                        .await?;
                    return Err(e.into());
                }
            };

            self.app_state()
                .auth_repo()
                .insert_account_event_log(
                    Some(user.id),
                    Some(user.email),
                    AccountEventType::Refresh,
                    AccountEventStatus::Blocked,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    Some(json!({
                        "error": "Inactive user".to_string()
                    })),
                )
                .await?;
            return Err(AuthServiceError::Unauthorized);
        }

        let family_id = match current_refresh_token_claims.family_id() {
            Some(family_id) => family_id,
            None => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(user.email),
                        AccountEventType::Refresh,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": "missing family_id".to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::RefreshTokenError(
                    "missing family_id".to_string(),
                ));
            }
        };

        let _ = match self
            .app_state()
            .auth_repo()
            .get_refresh_token(current_refresh_token_claims.jti())
            .await
        {
            Ok(refresh_token_record) => refresh_token_record,
            Err(e) => {
                match self
                    .app_state()
                    .auth_repo()
                    .revoke_refresh_tokens_by_family_id(family_id)
                    .await
                {
                    Ok(_) => (),
                    Err(e) => {
                        self.app_state()
                            .auth_repo()
                            .insert_account_event_log(
                                Some(user.id),
                                Some(user.email),
                                AccountEventType::Refresh,
                                AccountEventStatus::Error,
                                Some(client_context.ip),
                                client_context.user_agent.clone(),
                                Some(json!({
                                    "error": e.to_string()
                                })),
                            )
                            .await?;
                        return Err(e.into());
                    }
                };

                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(user.email),
                        AccountEventType::Refresh,
                        AccountEventStatus::Blocked,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Unauthorized);
            }
        };

        let active_user_tenant = match self
            .app_state()
            .auth_repo()
            .get_user_active_tenant(user.id)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(user.email),
                        AccountEventType::Refresh,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(e.into());
            }
        };

        let active_tenant_id = match active_user_tenant {
            None => None,
            Some(user_tenant) => Some(user_tenant.tenant_id),
        };

        let (access_token, access_token_claims) = match gen_jwt(
            user.id,
            self.app_state().config().auth().jwt_issuer().to_string(),
            format!("{}-api", self.app_state().config().auth().jwt_audience()),
            match gen_exp(
                self.app_state()
                    .config()
                    .auth()
                    .access_token_expiration_mins(),
            ) {
                Ok(v) => v,
                Err(e) => {
                    self.app_state()
                        .auth_repo()
                        .insert_account_event_log(
                            Some(user.id),
                            Some(user.email),
                            AccountEventType::Refresh,
                            AccountEventStatus::Error,
                            Some(client_context.ip),
                            client_context.user_agent.clone(),
                            Some(json!({
                                "error": e.to_string()
                            })),
                        )
                        .await?;
                    return Err(e);
                }
            },
            user.locale.clone(),
            user.timezone()?,
            active_tenant_id,
            self.app_state().config().auth().jwt_secret().as_bytes(),
            None,
        ) {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(user.email),
                        AccountEventType::Refresh,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Token(e.to_string()));
            }
        };

        let (new_refresh_token, new_refresh_token_claims) = match gen_jwt(
            user.id,
            self.app_state().config().auth().jwt_issuer().to_string(),
            format!("{}-auth", self.app_state().config().auth().jwt_audience()),
            current_refresh_token_claims.exp(),
            user.locale.clone(),
            user.timezone()?,
            active_tenant_id,
            self.app_state().config().auth().jwt_secret().as_bytes(),
            current_refresh_token_claims.family_id(),
        ) {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(user.email),
                        AccountEventType::Refresh,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Token(e.to_string()));
            }
        };

        match self
            .app_state()
            .auth_repo()
            .insert_refresh_token(&new_refresh_token_claims)
            .await
        {
            Ok(_) => (),
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(user.email),
                        AccountEventType::Refresh,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(e.into());
            }
        };

        match self
            .app_state()
            .auth_repo()
            .consume_refresh_token(
                current_refresh_token_claims.jti(),
                new_refresh_token_claims.jti(),
            )
            .await
        {
            Ok(_) => (),
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(user.id),
                        Some(user.email),
                        AccountEventType::Refresh,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(e.into());
            }
        };

        let _ = self
            .app_state()
            .auth_repo()
            .insert_account_event_log(
                Some(user.id),
                Some(user.email.clone()),
                AccountEventType::Refresh,
                AccountEventStatus::Success,
                Some(client_context.ip),
                client_context.user_agent.clone(),
                None,
            )
            .await?;

        Ok((
            access_token,
            access_token_claims,
            new_refresh_token,
            new_refresh_token_claims,
            user.into(),
        ))
    }

    async fn logout(
        &self,
        jar: CookieJar,
        client_context: &ClientContext,
    ) -> AuthServiceResult<()> {
        let refresh_token = jar
            .get("refresh_token")
            .ok_or_else(|| AuthServiceError::Unauthorized)?
            .value_trimmed()
            .to_string();
        let dangerous_refresh_claims = match Claims::dangerous_from_token_allow_expired(
            &refresh_token,
            self.app_state().config().auth().jwt_secret().as_bytes(),
            self.app_state().config().auth().jwt_issuer(),
            &format!("{}-auth", self.app_state().config().auth().jwt_audience()),
        ) {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        None,
                        None,
                        AccountEventType::Logout,
                        AccountEventStatus::Failure,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::Unauthorized);
            }
        };

        let family_id = match dangerous_refresh_claims.family_id() {
            Some(family_id) => family_id,
            None => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(dangerous_refresh_claims.sub()),
                        Some(dangerous_refresh_claims.sub().to_string()),
                        AccountEventType::Logout,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": "missing family_id".to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::RefreshTokenError(
                    "missing family_id".to_string(),
                ));
            }
        };
        match self
            .app_state()
            .auth_repo()
            .revoke_refresh_tokens_by_family_id(family_id)
            .await
        {
            Ok(_) => (),
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(dangerous_refresh_claims.sub()),
                        Some(dangerous_refresh_claims.sub().to_string()),
                        AccountEventType::Logout,
                        AccountEventStatus::Error,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": "missing family_id".to_string()
                        })),
                    )
                    .await?;
                return Err(e.into());
            }
        };

        let _ = self
            .app_state()
            .auth_repo()
            .insert_account_event_log(
                Some(dangerous_refresh_claims.sub()),
                Some(dangerous_refresh_claims.sub().to_string()),
                AccountEventType::Logout,
                AccountEventStatus::Success,
                Some(client_context.ip),
                client_context.user_agent.clone(),
                None,
            )
            .await?;

        Ok(())
    }

    async fn try_register(&self, payload: &RegisterRequest) -> AuthServiceResult<()> {
        let password_hash = generate_password_hash(payload.password.as_str()?.as_bytes())?;

        let user = self
            .app_state()
            .auth_repo()
            .insert_user(payload, &password_hash)
            .await
            .map_err(|e| {
                if e.is_unique_violation() {
                    AuthServiceError::UserExists
                } else {
                    e.into()
                }
            })?;
        let email_verification = self
            .app_state()
            .auth_repo()
            .insert_email_verification(user.id)
            .await?;
        send_email_verification(self.app_state(), &user, email_verification).await?;
        Ok(())
    }
    async fn verify_email(&self, token: &str) -> AuthServiceResult<()> {
        let parsed_token =
            Uuid::parse_str(token).map_err(|_| AuthServiceError::InvalidEmailValidationToken)?;
        let email_verification = self
            .app_state()
            .auth_repo()
            .get_email_verification(parsed_token)
            .await
            .map_err(|_| AuthServiceError::InvalidEmailValidationToken)?;
        let mut user = self
            .app_state()
            .auth_repo()
            .get_user_by_id(email_verification.user_id)
            .await?;
        user.status = String::from("pending");
        self.app_state().auth_repo().update_user(&user).await?;
        self.app_state()
            .auth_repo()
            .invalidate_email_verification(email_verification.id)
            .await?;
        Ok(())
    }
    async fn resend_email_verification(
        &self,
        payload: ResendEmailValidationRequest,
    ) -> AuthServiceResult<()> {
        let user = self
            .app_state()
            .auth_repo()
            .get_user_by_email(payload.email.as_str()?)
            .await
            .map_err(|_| AuthServiceError::EmailValidationResend)?;
        if user.need_email_verification() {
            let email_verification = self
                .app_state()
                .auth_repo()
                .insert_email_verification(user.id)
                .await?;
            send_email_verification(self.app_state(), &user, email_verification).await?;
            Ok(())
        } else {
            Err(AuthServiceError::EmailValidationResend)
        }
    }

    async fn forgotten_password(
        &self,
        payload: ForgottenPasswordRequest,
        client_context: &ClientContext,
    ) -> AuthServiceResult<()> {
        rate_limit_by_event_type(
            120,
            5,
            self.app_state(),
            Some(payload.email.to_string()),
            client_context,
            AccountEventType::PasswordResetRequest,
        )
        .await?;
        rate_limit_by_event_status(
            60,
            10,
            self.app_state(),
            Some(payload.email.to_string()),
            client_context,
            AccountEventStatus::Failure,
            AccountEventType::PasswordResetRequest,
        )
        .await?;
        let user = match self
            .app_state()
            .auth_repo()
            .get_user_by_email(payload.email.as_str()?)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        None,
                        Some(payload.email.to_string()),
                        AccountEventType::PasswordResetRequest,
                        AccountEventStatus::Failure,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                let sleep_secs = rand::rng().random_range(1000..=6000);
                sleep(TokioDuration::from_millis(sleep_secs)).await;
                return Ok(());
            }
        };
        if user.is_active() {
            let forgotten_password = self
                .app_state()
                .auth_repo()
                .insert_forgotten_password(user.id)
                .await?;
            send_forgotten_password_email(self.app_state(), &user, forgotten_password).await?;
            self.app_state()
                .auth_repo()
                .insert_account_event_log(
                    Some(user.id),
                    Some(payload.email.to_string()),
                    AccountEventType::PasswordResetRequest,
                    AccountEventStatus::Success,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    None,
                )
                .await?;
            let sleep_secs = rand::rng().random_range(1000..=4000);
            sleep(TokioDuration::from_millis(sleep_secs)).await;
            Ok(())
        } else {
            self.app_state()
                .auth_repo()
                .insert_account_event_log(
                    Some(user.id),
                    Some(payload.email.to_string()),
                    AccountEventType::PasswordResetRequest,
                    AccountEventStatus::Failure,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    Some(json!({
                        "error": "Inactive user".to_string()
                    })),
                )
                .await?;
            let sleep_secs = rand::rng().random_range(1000..=6000);
            sleep(TokioDuration::from_millis(sleep_secs)).await;
            Ok(())
        }
    }
    async fn new_password(
        &self,
        payload: NewPasswordRequest,
        client_context: &ClientContext,
    ) -> AuthServiceResult<()> {
        rate_limit_by_event_type(
            120,
            5,
            self.app_state(),
            Some(payload.token.to_string()),
            client_context,
            AccountEventType::PasswordChange,
        )
        .await?;
        rate_limit_by_event_status(
            60,
            10,
            self.app_state(),
            Some(payload.token.to_string()),
            client_context,
            AccountEventStatus::Failure,
            AccountEventType::PasswordChange,
        )
        .await?;

        let forgotten_password = match self
            .app_state()
            .auth_repo()
            .get_forgotten_password(payload.token.as_uuid()?)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        None,
                        Some(payload.token.to_string()),
                        AccountEventType::PasswordChange,
                        AccountEventStatus::Failure,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::InvalidForgottenPasswordToken);
            }
        };

        let mut user = match self
            .app_state()
            .auth_repo()
            .get_user_by_id(forgotten_password.user_id)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                self.app_state()
                    .auth_repo()
                    .insert_account_event_log(
                        Some(forgotten_password.user_id),
                        Some(payload.token.to_string()),
                        AccountEventType::PasswordChange,
                        AccountEventStatus::Failure,
                        Some(client_context.ip),
                        client_context.user_agent.clone(),
                        Some(json!({
                            "error": e.to_string()
                        })),
                    )
                    .await?;
                return Err(AuthServiceError::InvalidForgottenPasswordToken);
            }
        };

        if user.is_active() {
            user.password_hash = match generate_password_hash(payload.password.as_str()?.as_bytes())
            {
                Ok(v) => v,
                Err(e) => {
                    self.app_state()
                        .auth_repo()
                        .insert_account_event_log(
                            Some(user.id),
                            Some(user.email),
                            AccountEventType::PasswordChange,
                            AccountEventStatus::Error,
                            Some(client_context.ip),
                            client_context.user_agent.clone(),
                            Some(json!({
                                "error": e.to_string()
                            })),
                        )
                        .await?;
                    return Err(e);
                }
            };

            match self.app_state().auth_repo().update_user(&user).await {
                Ok(_) => (),
                Err(e) => {
                    self.app_state()
                        .auth_repo()
                        .insert_account_event_log(
                            Some(user.id),
                            Some(user.email),
                            AccountEventType::PasswordChange,
                            AccountEventStatus::Error,
                            Some(client_context.ip),
                            client_context.user_agent.clone(),
                            Some(json!({
                                "error": e.to_string()
                            })),
                        )
                        .await?;
                    return Err(e.into());
                }
            };
            match self
                .app_state()
                .auth_repo()
                .invalidate_forgotten_password(forgotten_password.id)
                .await
            {
                Ok(_) => (),
                Err(e) => {
                    self.app_state()
                        .auth_repo()
                        .insert_account_event_log(
                            Some(user.id),
                            Some(user.email),
                            AccountEventType::PasswordChange,
                            AccountEventStatus::Error,
                            Some(client_context.ip),
                            client_context.user_agent.clone(),
                            Some(json!({
                                "error": e.to_string()
                            })),
                        )
                        .await?;
                    return Err(e.into());
                }
            };
            self.app_state()
                .auth_repo()
                .insert_account_event_log(
                    Some(user.id),
                    Some(user.email),
                    AccountEventType::PasswordChange,
                    AccountEventStatus::Success,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    None,
                )
                .await?;
            Ok(())
        } else {
            self.app_state()
                .auth_repo()
                .insert_account_event_log(
                    Some(user.id),
                    Some(user.email),
                    AccountEventType::PasswordChange,
                    AccountEventStatus::Blocked,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    Some(json!({
                        "error": "Inactive user".to_string()
                    })),
                )
                .await?;
            Err(AuthServiceError::UserInactive)
        }
    }
}

pub fn gen_refresh_cookie(
    refresh_token: String,
    secure_cookie: bool,
    refresh_token_expiration_mins: u64,
) -> AuthServiceResult<Cookie<'static>> {
    let max_age: i64 = refresh_token_expiration_mins.try_into().map_err(|_| {
        AuthServiceError::RefreshCookieError(
            "refresh_token_expiration_mins could not be converted to i64",
        )
    })?;
    Ok(Cookie::build(("refresh_token", refresh_token))
        .http_only(true)
        .secure(secure_cookie)
        .same_site(SameSite::Strict)
        .path("/api/auth/t")
        .max_age(TimeDuration::minutes(max_age))
        .build())
}

async fn rate_limit_by_event_status<T>(
    attempt_interval_mins: i64,
    max_attempts: i64,
    auth_module: &T,
    identifier: Option<String>,
    client_context: &ClientContext,
    event_status: AccountEventStatus,
    event_type: AccountEventType,
) -> AuthServiceResult<()>
where
    T: AppStateInterface,
{
    let event_log_entries = match auth_module
        .auth_repo()
        .account_event_log_ip_and_event_status_count(
            client_context.ip,
            event_status,
            attempt_interval_mins,
        )
        .await
    {
        Ok(val) => val,
        Err(e) => {
            auth_module
                .auth_repo()
                .insert_account_event_log(
                    None,
                    identifier,
                    event_type,
                    AccountEventStatus::Error,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    Some(json!({
                        "error": e.to_string()
                    })),
                )
                .await?;
            return Err(AuthServiceError::TooManyAttempts(attempt_interval_mins));
        }
    };

    if event_log_entries >= max_attempts {
        auth_module
            .auth_repo()
            .insert_account_event_log(
                None,
                identifier,
                event_type,
                AccountEventStatus::Blocked,
                Some(client_context.ip),
                client_context.user_agent.clone(),
                Some(json!({
                    "error":
                        AuthServiceError::TooManyAttempts(attempt_interval_mins).to_string()
                })),
            )
            .await?;
        return Err(AuthServiceError::TooManyAttempts(attempt_interval_mins));
    }
    Ok(())
}

async fn rate_limit_by_event_type<T>(
    attempt_interval_mins: i64,
    max_attempts: i64,
    auth_module: &T,
    identifier: Option<String>,
    client_context: &ClientContext,
    event_type: AccountEventType,
) -> AuthServiceResult<()>
where
    T: AppStateInterface,
{
    let event_log_entries = match auth_module
        .auth_repo()
        .account_event_log_by_ip_and_event_type_count(
            client_context.ip,
            event_type.clone(),
            attempt_interval_mins,
        )
        .await
    {
        Ok(val) => val,
        Err(e) => {
            auth_module
                .auth_repo()
                .insert_account_event_log(
                    None,
                    identifier,
                    event_type,
                    AccountEventStatus::Error,
                    Some(client_context.ip),
                    client_context.user_agent.clone(),
                    Some(json!({
                        "error": e.to_string()
                    })),
                )
                .await?;
            return Err(AuthServiceError::TooManyAttempts(attempt_interval_mins));
        }
    };

    if event_log_entries >= max_attempts {
        auth_module
            .auth_repo()
            .insert_account_event_log(
                None,
                identifier,
                event_type,
                AccountEventStatus::Blocked,
                Some(client_context.ip),
                client_context.user_agent.clone(),
                Some(json!({
                    "error":
                        AuthServiceError::TooManyAttempts(attempt_interval_mins).to_string()
                })),
            )
            .await?;
        return Err(AuthServiceError::TooManyAttempts(attempt_interval_mins));
    }
    Ok(())
}

fn gen_exp(expiration_mins: u64) -> AuthServiceResult<usize> {
    (Utc::now()
        + Duration::minutes(expiration_mins.try_into().map_err(|_| {
            AuthServiceError::Token(
                "refresh_token_expiration_mins can not be converted to i64".to_string(),
            )
        })?))
    .timestamp()
    .try_into()
    .map_err(|_| AuthServiceError::Token("exp can not be converted to usize".to_string()))
}

#[expect(clippy::too_many_arguments)]
fn gen_jwt(
    sub: Uuid,
    iss: String,
    aud: String,
    exp: usize,
    loc: String,
    tz: Tz,
    active_tenant_id: Option<Uuid>,
    encoding_key: &[u8],
    family_id: Option<Uuid>,
) -> AuthServiceResult<(String, Claims)> {
    let now = Utc::now().timestamp() as usize;
    let nbf = now;

    let claims = Claims::new(
        sub,
        exp,
        now,
        nbf,
        iss,
        aud,
        Uuid::now_v7(),
        loc,
        tz,
        family_id,
        active_tenant_id,
    );

    Ok((
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(encoding_key),
        )
        .map_err(|e| AuthServiceError::Token(e.to_string()))?,
        claims,
    ))
}

fn generate_password_hash(password: &[u8]) -> AuthServiceResult<String> {
    Argon2::default()
        .hash_password(password)
        .map(|hash| hash.to_string())
        .map_err(|e| AuthServiceError::Hash(e.to_string()))
}

async fn send_email_verification<T>(
    auth_module: &T,
    user: &User,
    email_verification: EmailVerification,
) -> AuthServiceResult<()>
where
    T: AppStateInterface,
{
    let handlebars = Handlebars::new();
    let hostname = auth_module.config().server().public_base_url().to_owned();
    let verification_uuid = email_verification.id;
    let verification_link = format!("https://{hostname}/email_megerosites/{verification_uuid}");
    let email = Message::builder()
        .from(Mailbox::new(
            Some(auth_module.config().mail().default_from_name().to_owned()),
            auth_module
                .config()
                .mail()
                .default_from()
                .parse()
                .map_err(|e: AddressError| AuthServiceError::MailTransport(e.to_string()))?,
        ))
        .to(Mailbox::new(
            None,
            user.email
                .parse()
                .map_err(|e: AddressError| AuthServiceError::MailTransport(e.to_string()))?,
        ))
        .subject("Kérlek, erősítsd meg az e-mail címedet!")
        .header(ContentType::TEXT_HTML)
        .body(
            handlebars
                .render_template(
                    r##"
                <p style="font-weight: bold; margin-bottom: 25px;">
                    Kedves {{last_name}} {{first_name}}!
                </p>
                <p>
                    Kérlek a következő hivatkozásra kattintva erősítsd meg az e-mail címedet!<br>
                    <a href="{{verification_link}}">{{verification_link}}</a>
                </p>
                "##,
                    &json!({
                        "last_name": user.last_name,
                        "first_name": user.first_name,
                        "verification_link": verification_link,
                    }),
                )
                .map_err(|e| AuthServiceError::MailTransport(e.to_string()))?,
        )
        .map_err(|e| AuthServiceError::MailTransport(e.to_string()))?;

    match auth_module.send(email).await {
        Ok(_) => Ok(()),
        Err(e) => Err(AuthServiceError::MailTransport(e.to_string())),
    }
}

async fn send_forgotten_password_email<T>(
    auth_module: &T,
    user: &User,
    forgotten_password: ForgottenPassword,
) -> AuthServiceResult<()>
where
    T: AppStateInterface,
{
    let handlebars = Handlebars::new();
    let hostname = auth_module.config().server().public_base_url().to_owned();
    let forgotten_password_uuid = forgotten_password.id;
    let forgotten_password_link =
        format!("https://{hostname}/elfelejtett_jelszo/{forgotten_password_uuid}");
    let email = Message::builder()
            .from(Mailbox::new(
                Some(auth_module.config().mail().default_from_name().to_owned()),
                auth_module
                    .config()
                    .mail()
                    .default_from()
                    .parse()
                    .map_err(|e: AddressError| AuthServiceError::MailTransport(e.to_string()))?,
            ))
            .to(Mailbox::new(
                None,
                user
                    .email
                    .parse()
                    .map_err(|e: AddressError| AuthServiceError::MailTransport(e.to_string()))?,
            ))
            .subject("Elfelejtett jelszó")
            .header(ContentType::TEXT_HTML)
            .body(
                handlebars
                    .render_template(
                        r##"
                <p style="font-weight: bold; margin-bottom: 25px;">
                    Kedves {{last_name}} {{first_name}}!
                </p>
                <p>
                    A következő hivatkozásra kattintva megváltoztathatod a fiókodhoz tartozó jelszavadat.<br>
                    Ha nem te kérted a jelszó emlékeztető e-mail-t, ne használd a hivatkozást 
                    és értesítd a rendszergazdát a következő e-mail címen: {{admin_email}}!<br>
                    <a href="{{forgotten_password_link}}">{{forgotten_password_link}}</a>
                </p>
                "##,
                        &json!({
                            "last_name": user.last_name,
                            "first_name": user.first_name,
                            "forgotten_password_link": forgotten_password_link,
                            "admin_email": auth_module
                            .config()
                            .mail()
                            .default_notification_email()
                        }),
                    )
                    .map_err(|e| AuthServiceError::MailTransport(e.to_string()))?,
            )
            .map_err(|e| AuthServiceError::MailTransport(e.to_string()))?;

    match auth_module.send(email).await {
        Ok(_) => Ok(()),
        Err(e) => Err(AuthServiceError::MailTransport(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_password_hash() {
        let hash = generate_password_hash("correctpassword".as_bytes()).unwrap();
        let hash = PasswordHash::new(&hash).unwrap();
        assert!(
            Argon2::default()
                .verify_password("correctpassword".as_bytes(), &hash)
                .is_ok()
        )
    }
}
