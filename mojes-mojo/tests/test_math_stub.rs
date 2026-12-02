use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_math_round_static_call() {
    let expr: Expr = parse_quote! {
        Math::round(3.7)
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Math.round("), "expected Math.round, got: {}", js);
}

#[test]
fn test_math_random_static_call() {
    let expr: Expr = parse_quote! {
        Math::random()
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Math.random()"), "expected Math.random, got: {}", js);
}
