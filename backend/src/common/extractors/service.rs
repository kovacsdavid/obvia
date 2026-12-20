use std::convert::Infallible;
use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::common::service::BaseService;
use crate::manager::auth::middleware::AuthenticatedUser;

pub struct AuthenticatedService<A: Send + Sync>(pub BaseService<A>);
pub struct PublicService<A: Send + Sync>(pub BaseService<A>);

impl<A: Send + Sync> FromRequestParts<Arc<A>> for AuthenticatedService<A> {
    type Rejection = <AuthenticatedUser as FromRequestParts<Arc<A>>>::Rejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<A>,
    ) -> Result<Self, Self::Rejection> {
        let AuthenticatedUser(claims) = AuthenticatedUser::from_request_parts(parts, state).await?;
        Ok(Self(BaseService::new(Some(claims), Arc::clone(state))))
    }
}

impl<A: Send + Sync> FromRequestParts<Arc<A>> for PublicService<A> {
    type Rejection = Infallible;

    async fn from_request_parts(
        _parts: &mut Parts,
        state: &Arc<A>,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self(BaseService::new(None, Arc::clone(state))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::Request;
    use uuid::Uuid;

    use crate::{
        common::error::v2::AppError,
        manager::auth::dto::claims::{Claims, ClaimsError},
    };

    fn test_claims(active_tenant: Option<Uuid>) -> Claims {
        Claims::new(
            Uuid::now_v7(),
            100,
            1,
            1,
            "issuer".to_string(),
            "audience".to_string(),
            Uuid::now_v7(),
            "hu-HU".to_string(),
            "Europe/Budapest".parse().unwrap(),
            None,
            active_tenant,
        )
    }

    #[tokio::test]
    async fn authenticated_service_owns_claims_and_uses_state() {
        let tenant_id = Uuid::now_v7();
        let claims = test_claims(Some(tenant_id));
        let state = Arc::new(String::from("state"));
        let (mut parts, _) = Request::new(()).into_parts();
        parts.extensions.insert(claims.clone());

        let AuthenticatedService(service) =
            AuthenticatedService::from_request_parts(&mut parts, &state)
                .await
                .unwrap();
        drop(parts);

        assert_eq!(service.claims().unwrap(), &claims);
        assert_eq!(service.active_tenant().unwrap(), tenant_id);
        assert!(std::ptr::eq(service.app_state(), state.as_ref()));
    }

    #[tokio::test]
    async fn authenticated_service_rejects_missing_claims() {
        let state = Arc::new(());
        let (mut parts, _) = Request::new(()).into_parts();

        let rejection = AuthenticatedService::from_request_parts(&mut parts, &state)
            .await
            .err()
            .unwrap();

        assert_eq!(rejection, AppError::from(ClaimsError::MissingClaims));
    }

    #[tokio::test]
    async fn authenticated_service_preserves_missing_tenant() {
        let state = Arc::new(());
        let (mut parts, _) = Request::new(()).into_parts();
        parts.extensions.insert(test_claims(None));

        let AuthenticatedService(service) =
            AuthenticatedService::from_request_parts(&mut parts, &state)
                .await
                .unwrap();

        assert!(service.claims().is_ok());
        assert!(service.active_tenant().is_err());
    }

    #[tokio::test]
    async fn public_service_has_no_claims_even_when_extensions_contain_them() {
        let state = Arc::new(String::from("state"));
        let (mut parts, _) = Request::new(()).into_parts();
        parts.extensions.insert(test_claims(Some(Uuid::now_v7())));

        let PublicService(service) = PublicService::from_request_parts(&mut parts, &state)
            .await
            .unwrap();

        assert!(service.claims().is_err());
        assert!(service.active_tenant().is_err());
        assert!(std::ptr::eq(service.app_state(), state.as_ref()));
    }
}
