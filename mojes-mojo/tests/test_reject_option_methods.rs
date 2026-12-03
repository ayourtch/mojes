use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_flat_map_rejected() {
    let expr: Expr = parse_quote! {
        value.flat_map(|x| f(x))
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
    let msg = r.unwrap_err();
    assert!(msg.contains(".flat_map("), "expected guidance, got: {}", msg);
}

#[test]
fn test_and_then_rejected() {
    let expr: Expr = parse_quote! {
        value.and_then(|x| g(x))
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_or_else_rejected() {
    let expr: Expr = parse_quote! {
        value.or_else(|| fallback())
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_ok_or_rejected() {
    let expr: Expr = parse_quote! {
        value.ok_or("missing")
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_map_err_rejected() {
    let expr: Expr = parse_quote! {
        value.map_err(|e| transform(e))
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_unwrap_err_rejected() {
    let expr: Expr = parse_quote! {
        value.unwrap_err()
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}
