//! Contrato de resposta para endpoints não implementados.
//!
//! Todos os endpoints de tenant (não health) retornam 501 com este envelope
//! até a implementação do v0.1.0, seguindo o princípio "Explicit Feature State".

use serde::Serialize;
use std::fmt;

/// Resposta padronizada para funcionalidade não implementada.
#[derive(Debug, Clone, Serialize)]
pub struct NotImplementedResponse {
    pub detail: String,
    pub route: String,
}

impl NotImplementedResponse {
    pub fn new(route: impl Into<String>) -> Self {
        Self {
            detail: "NOT_IMPLEMENTED".into(),
            route: route.into(),
        }
    }
}

impl fmt::Display for NotImplementedResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NOT_IMPLEMENTED: {}", self.route)
    }
}

/// Gera o corpo da resposta 501 para uma rota de contrato.
pub fn not_implemented_response(route: &str) -> String {
    serde_json::to_string(&NotImplementedResponse::new(route)).unwrap()
}

/// Verifica se o caminho e método correspondem a uma rota de contrato 501.
/// Suporta placeholders `{id}` no padrão.
pub fn route_is_contract(method: &str, path: &str) -> bool {
    crate::NOT_IMPLEMENTED_ROUTES
        .iter()
        .any(|(m, p)| *m == method && route_matches(path, p))
}

/// Verifica se o caminho é uma rota ativa (health).
pub fn route_is_active(method: &str, path: &str) -> bool {
    crate::ACTIVE_ROUTES
        .iter()
        .any(|(m, p)| *m == method && *p == path)
}

/// Compara um caminho de requisição com um padrão de rota (suporta {id}).
fn route_matches(path: &str, pattern: &str) -> bool {
    let p_segments: Vec<&str> = pattern.split('/').collect();
    let r_segments: Vec<&str> = path.split('/').collect();
    if p_segments.len() != r_segments.len() {
        return false;
    }
    for (p, r) in p_segments.iter().zip(r_segments.iter()) {
        if p.starts_with('{') && p.ends_with('}') {
            if r.is_empty() {
                return false;
            }
        } else if p != r {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_implemented_response_has_explicit_detail_and_route() {
        let resp = NotImplementedResponse::new("GET /api/v1/policies");
        assert_eq!(resp.detail, "NOT_IMPLEMENTED");
        assert_eq!(resp.route, "GET /api/v1/policies");
        let serialized = serde_json::to_string(&resp).unwrap();
        assert!(serialized.contains("NOT_IMPLEMENTED"));
        assert!(serialized.contains("GET /api/v1/policies"));
    }

    #[test]
    fn not_implemented_response_json_is_valid() {
        let body = not_implemented_response("POST /api/v1/policies");
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["detail"], "NOT_IMPLEMENTED");
        assert_eq!(parsed["route"], "POST /api/v1/policies");
    }

    #[test]
    fn route_matches_placeholder() {
        assert!(route_matches(
            "/api/v1/policies/abc-123",
            "/api/v1/policies/{id}"
        ));
        assert!(!route_matches("/api/v1/policies/", "/api/v1/policies/{id}"));
        assert!(route_matches(
            "/api/v1/repositories/my-repo",
            "/api/v1/repositories/{id}"
        ));
        assert!(!route_matches("/api/v1/other", "/api/v1/policies/{id}"));
    }

    #[test]
    fn route_is_contract_detects_known_routes() {
        assert!(route_is_contract("GET", "/api/v1/policies"));
        assert!(route_is_contract("GET", "/api/v1/policies/abc-123"));
        assert!(route_is_contract("POST", "/api/v1/repositories"));
        assert!(!route_is_contract("GET", "/health/live"));
        assert!(!route_is_contract("GET", "/api/v1/unknown"));
    }

    #[test]
    fn route_is_active_detects_health() {
        assert!(route_is_active("GET", "/health/live"));
        assert!(route_is_active("GET", "/health/ready"));
        assert!(!route_is_active("GET", "/api/v1/policies"));
    }

    #[test]
    fn no_fabricated_data_in_not_implemented() {
        for (_method, path) in crate::NOT_IMPLEMENTED_ROUTES {
            let body = not_implemented_response(path);
            assert!(!body.contains("tenant"));
            assert!(!body.contains("cluster"));
            assert!(!body.contains("capacity"));
            assert!(!body.contains("mock"));
        }
    }
}
