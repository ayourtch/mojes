use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_random_uuid_emits_crypto_random_uuid() {
    let expr: Expr = parse_quote! {
        random_uuid()
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("crypto.randomUUID()"), "expected crypto.randomUUID(), got: {}", js);
}
