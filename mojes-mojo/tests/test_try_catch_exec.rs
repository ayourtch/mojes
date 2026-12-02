use boa_engine::{Context, Source};
use mojes_mojo::*;
use syn::{parse_quote, Block};

fn run_async_block(js_block: &str) -> String {
    let mut context = Context::default();
    let program = format!(
        "(async function __probe() {{ {} }})()",
        js_block
    );
    context
        .eval(Source::from_bytes(&program))
        .expect("eval failed");
    let mut result = None;
    for _ in 0..100 {
        context.run_jobs();
        let v = context.eval(Source::from_bytes("typeof __probe_result !== 'undefined' ? __probe_result : undefined")).unwrap();
        if v.is_undefined() == false {
            result = v.as_string().map(|s| s.to_std_string().unwrap());
            break;
        }
    }
    result.unwrap_or_default()
}

#[test]
fn test_await_try_success_executes_in_boa() {
    let block: Block = parse_quote! {
        {
            async fn ok_fn() -> String {
                let result = Promise::resolve("hello").await?;
                result
            }
        }
    };
    let js = rust_block_to_js(&block);
    println!("JS: {}", &js);
    let wrapped = format!(
        "var __out;\n{}\n(async function() {{\n  var r = await ok_fn();\n  __out = r;\n}})();",
        js
    );
    let mut context = Context::default();
    context.eval(Source::from_bytes(&wrapped)).unwrap();
    for _ in 0..100 {
        context.run_jobs();
        let v = context.eval(Source::from_bytes("typeof __out !== 'undefined' ? __out : undefined")).unwrap();
        if !v.is_undefined() {
            assert_eq!(v.as_string().map(|s| s.to_std_string().unwrap()), Some("hello".to_string()));
            return;
        }
    }
    panic!("async fn never resolved in boa");
}

#[test]
fn test_await_try_failure_captures_error() {
    let block: Block = parse_quote! {
        {
            async fn bad_fn() -> String {
                let result = Promise::reject("boom").await?;
                result
            }
        }
    };
    let js = rust_block_to_js(&block);
    println!("JS: {}", &js);
    let wrapped = format!(
        "var __out;\n{}\n(async function() {{\n  var r = await bad_fn();\n  __out = r.error ? ('error:' + r.error) : ('ok:' + r);\n}})();",
        js
    );
    let mut context = Context::default();
    context.eval(Source::from_bytes(&wrapped)).unwrap();
    for _ in 0..100 {
        context.run_jobs();
        let v = context.eval(Source::from_bytes("typeof __out !== 'undefined' ? __out : undefined")).unwrap();
        if !v.is_undefined() {
            assert_eq!(v.as_string().map(|s| s.to_std_string().unwrap()), Some("error:boom".to_string()));
            return;
        }
    }
    panic!("async fn never resolved in boa");
}
