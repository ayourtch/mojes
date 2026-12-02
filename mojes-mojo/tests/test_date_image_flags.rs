use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_regex_flags_emit_reg_exp_with_flags() {
    let expr: Expr = parse_quote! {
        Regex::new("-", "gi")
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("new RegExp("), "expected new RegExp, got: {}", js);
    assert!(js.contains("gi"), "expected flags in RegExp, got: {}", js);
}

#[test]
fn test_date_new_emits_native_date() {
    let expr: Expr = parse_quote! {
        Date::new()
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("new Date()"), "expected new Date(), got: {}", js);
}

#[test]
fn test_image_new_emits_native_image() {
    let expr: Expr = parse_quote! {
        Image::new()
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("new Image()"), "expected new Image(), got: {}", js);
}

#[test]
fn test_date_now_emits_native_date_now() {
    let expr: Expr = parse_quote! {
        Date::now()
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Date.now()"), "expected Date.now(), got: {}", js);
}
