use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_next_is_rejected_with_clear_message() {
    let expr: Expr = parse_quote! {
        parts.next().unwrap()
    };
    let result = try_rust_expr_to_js(&expr);
    // old behavior emitted `parts.next().unwrap()` verbatim -> broken JS
    assert!(result.is_err(), "expected an error, got: {:?}", result);
    let msg = result.unwrap_err();
    assert!(msg.contains(".next()"), "expected guidance mentioning .next(), got: {}", msg);
}

#[test]
fn test_expect_is_rejected_with_clear_message() {
    let expr: Expr = parse_quote! {
        value.expect("must exist")
    };
    let result = try_rust_expr_to_js(&expr);
    assert!(result.is_err(), "expected an error, got: {:?}", result);
    let msg = result.unwrap_err();
    assert!(msg.contains(".expect("), "expected guidance mentioning .expect(, got: {}", msg);
}

#[test]
fn test_string_from_emits_native_string_call() {
    let expr: Expr = parse_quote! {
        String::from("hi")
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("String("), "expected String(, got: {}", js);
    assert!(!js.contains("String.from("), "String.from() is not valid JS, got: {}", js);
}
