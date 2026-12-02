use boa_engine::{Source, Context};
use mojes_mojo::*;
use syn::parse_quote;

fn eval_js(code: String) -> boa_engine::JsResult<boa_engine::JsValue> {
    let mut context = Context::default();
    context.eval(Source::from_bytes(&code))
}

#[test]
fn regex_new_and_test_execute_in_boa() {
    let block: syn::Block = parse_quote!({ Regex::new("-").is_match("a-b") });
    let js = rust_block_to_js(&block);
    println!("JS: {}", &js);
    let result = eval_js(format!("(function () {{ {} }})()", js)).unwrap();
    let bool_val = result.as_boolean();
    assert_eq!(bool_val, Some(true), "expected true from regex test, got {:?}", bool_val);
}
