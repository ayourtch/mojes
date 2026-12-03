use mojes_mojo::*;
use syn::parse_quote;

#[test]
fn test_not_is_empty_emits_length_check() {
    let expr: syn::Expr = parse_quote! {
        !x.is_empty()
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    // The must compile to `!(x.length === 0)`: negation over paren-checked comparison
    assert!(js.contains("!(x.length === 0)"), "expected !(x.length === 0), got: {}", js);
}
