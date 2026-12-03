use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_skip_rejected() {
    let expr: Expr = parse_quote! {
        parts.skip(2)
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_take_rejected() {
    let expr: Expr = parse_quote! {
        parts.take(3)
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_nth_rejected() {
    let expr: Expr = parse_quote! {
        parts.nth(2)
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_first_rejected() {
    let expr: Expr = parse_quote! {
        parts.first()
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_last_rejected() {
    let expr: Expr = parse_quote! {
        parts.last()
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}

#[test]
fn test_cloned_rejected() {
    let expr: Expr = parse_quote! {
        parts.cloned()
    };
    let r = try_rust_expr_to_js(&expr);
    assert!(r.is_err(), "expected error, got: {:?}", r);
}
