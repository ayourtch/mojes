use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_trim_end_matches_emits_ends_with_branch() {
    let expr: Expr = parse_quote! {
        "600px".trim_end_matches("px")
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("endsWith"), "expected endsWith, got: {}", js);
    assert!(js.contains("substring"), "expected substring, got: {}", js);
}
