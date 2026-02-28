use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    error::ErrorUnauthorized,
    http::header::{self, HeaderValue},
    Error, HttpMessage,
};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use futures_util::future::{ready, LocalBoxFuture, Ready};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};

use crate::utils::jwt::{validate_token, Claims};

// Define a struct to hold the authenticated user's claims
pub struct AuthenticatedUser(pub Claims);

// Authentication middleware
pub struct Authentication;

impl<S, B> Transform<S, ServiceRequest> for Authentication
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = AuthenticationMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthenticationMiddleware {
            service: Rc::new(service),
        }))
    }
}

pub struct AuthenticationMiddleware<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for AuthenticationMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = Rc::clone(&self.service);

        Box::pin(async move {
            // Check if the request has an Authorization header
            if let Some(auth_header) = req.headers().get(header::AUTHORIZATION) {
                if let Ok(auth_str) = auth_header.to_str() {
                    if auth_str.starts_with("Bearer ") {
                        let token = auth_str.trim_start_matches("Bearer ").trim();
                        if let Ok(claims) = validate_token(token) {
                            req.extensions_mut().insert(AuthenticatedUser(claims));
                        }
                    }
                }
            }
            // Always pass through — handlers check AuthenticatedUser themselves
            let res = service.call(req).await?;
            Ok(res)
        })
    }
}

// Extractor for roles
pub fn require_role(required_role: &str, claims: &Claims) -> Result<(), Error> {
    if claims.role == required_role || claims.role == "admin" {
        Ok(())
    } else {
        Err(ErrorUnauthorized("Insufficient permissions"))
    }
} 