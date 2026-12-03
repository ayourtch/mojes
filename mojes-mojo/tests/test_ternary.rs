use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_max_min_pass_through_to_math_max_min() {
    let expr: Expr = parse_quote! {
        (zoom + delta).max(0.3)
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Math.max"), "expected Math.max, got: {}", js);
}

#[test]
fn test_clamp_pass_through() {
    let expr: Expr = parse_quote! {
        value.clamp(0.3, 2.5)
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Math.max"), "expected Math.max, got: {}", js);
}
