//! Testes de contrato da API OpenDPP.
//!
//! Valida que: (1) todas as rotas de contrato são reconhecidas como 501;
//! (2) rotas ativas (health) não são 501; (3) o envelope 501 não vaza dados
//! fabricados; (4) a serialização JSON é válida.

use opendpp_api::{
    not_implemented_response, route_is_active, route_is_contract, NOT_IMPLEMENTED_ROUTES,
};

#[test]
fn contract_routes_return_501_shape() {
    for (method, path) in NOT_IMPLEMENTED_ROUTES {
        assert!(
            route_is_contract(method, path),
            "{method} {path} should be a contract route"
        );
        let body = not_implemented_response(path);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["detail"], "NOT_IMPLEMENTED");
        assert_eq!(parsed["route"].as_str().unwrap(), *path);
        assert!(!body.contains("tenant"));
        assert!(!body.contains("cluster"));
        assert!(!body.contains("capacity"));
        assert!(!body.contains("mock"));
    }
}

#[test]
fn active_routes_are_not_contract() {
    assert!(!route_is_contract("GET", "/health/live"));
    assert!(!route_is_contract("GET", "/health/ready"));
    assert!(route_is_active("GET", "/health/live"));
    assert!(route_is_active("GET", "/health/ready"));
}

#[test]
fn unknown_routes_are_not_contract() {
    assert!(!route_is_contract("GET", "/api/v1/nope"));
    assert!(!route_is_contract("GET", "/api/v1/also/unknown"));
    assert!(!route_is_active("GET", "/api/v1/nope"));
}
