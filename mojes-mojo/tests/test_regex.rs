use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_regex_new_emits_native_reg_exp() {
    let expr: Expr = parse_quote! {
        Regex::new("a-b")
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("new RegExp("), "expected native RegExp, got: {}", js);
}

#[test]
fn test_regex_replace_all_emits_native_replace() {
    let expr: Expr = parse_quote! {
        regex.replace_all(text, "_")
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains(".replace("), "expected .replace(), got: {}", js);
    assert!(!js.contains(".replace_all("), "expected no replace_all, got: {}", js);
}

#[test]
fn test_regex_is_match_emits_native_test() {
    let expr: Expr = parse_quote! {
        regex.is_match(text)
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains(".test("), "expected .test(), got: {}", js);
    assert!(!js.contains(".is_match("), "expected no is_match, got: {}", js);
}
