use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_delete_emits_native_delete() {
    let expr: Expr = parse_quote! {
        maps.delete(label)
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("delete"), "expected delete in output, got: {}", js);
    assert!(js.contains("label"), "expected key arg, got: {}", js);
}
