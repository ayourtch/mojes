use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_fetch_put_json_emits_native_fetch_with_init() {
    let expr: Expr = parse_quote! {
        fetch_put_json("/x", "body".to_string())
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("fetch("), "expected fetch(), got: {}", js);
    assert!(js.contains("PUT"), "expected PUT, got: {}", js);
}
