//! OpenDPP API boundary.
//!
//! Implementa as rotas do contrato v0 (`api/openapi/v1.yaml`).
//! Endpoints de dados respondem 501 NOT_IMPLEMENTED explícito até a
//! implementação do v0.1.0; apenas health checks estão ativos.
//! Nada é fabricado: nenhum tenant, cluster ou capacidade é inventado.

mod contract;

pub use contract::{
    not_implemented_response, route_is_active, route_is_contract, NotImplementedResponse,
};

/// Versão do contrato da API.
pub const API_VERSION: &str = "0.1.0-dev";

/// Rotas de contrato que retornam 501 NOT_IMPLEMENTED.
pub const NOT_IMPLEMENTED_ROUTES: &[(&str, &str)] = &[
    ("POST", "/api/v1/auth/login"),
    ("GET", "/api/v1/policies"),
    ("POST", "/api/v1/policies"),
    ("GET", "/api/v1/policies/{id}"),
    ("PUT", "/api/v1/policies/{id}"),
    ("DELETE", "/api/v1/policies/{id}"),
    ("POST", "/api/v1/policies/{id}/run"),
    ("GET", "/api/v1/recovery-points"),
    ("GET", "/api/v1/recovery-points/{id}"),
    ("DELETE", "/api/v1/recovery-points/{id}"),
    ("GET", "/api/v1/recovery-points/{id}/download"),
    ("POST", "/api/v1/recovery-points/{id}/restore"),
    ("GET", "/api/v1/repositories"),
    ("POST", "/api/v1/repositories"),
    ("GET", "/api/v1/repositories/{id}"),
    ("PUT", "/api/v1/repositories/{id}"),
    ("DELETE", "/api/v1/repositories/{id}"),
    ("POST", "/api/v1/repositories/{id}/test"),
    ("POST", "/api/v1/repositories/{id}/verify"),
    ("GET", "/api/v1/instances"),
    ("GET", "/api/v1/overview"),
    ("GET", "/api/v1/health"),
    ("GET", "/api/v1/metrics"),
    ("POST", "/api/v1/dr/restore"),
    ("GET", "/api/v1/dr/overview"),
];

/// Rotas ativas (health checks).
pub const ACTIVE_ROUTES: &[(&str, &str)] = &[
    ("GET", "/health/live"),
    ("GET", "/health/ready"),
    ("GET", "/api/v1/version"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_version_is_set() {
        assert!(!API_VERSION.is_empty());
    }

    #[test]
    fn all_contract_routes_are_under_api_v1() {
        for (_method, path) in NOT_IMPLEMENTED_ROUTES {
            assert!(
                path.starts_with("/api/v1/"),
                "route {path} not under /api/v1/"
            );
        }
    }
}
