use mojes_mojo::*;
use syn::{parse_quote, Expr};

#[test]
fn test_promise_all_transpiles_to_native_all() {
    let expr: Expr = parse_quote! {
        Promise::all(vec![resolve1(), resolve2()])
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Promise.all("), "expected Promise.all, got: {}", js);
    assert!(js.contains("["), "expected array arg, got: {}", js);
}

#[test]
fn test_promise_race_transpiles_to_native_race() {
    let expr: Expr = parse_quote! {
        Promise::race(vec![resolve1(), resolve2()])
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Promise.race("), "expected Promise.race, got: {}", js);
}

#[test]
fn test_promise_all_settled_transpiles_to_native_all_settled() {
    let expr: Expr = parse_quote! {
        Promise::all_settled(vec![resolve1(), resolve2()])
    };
    let js = rust_expr_to_js(&expr);
    println!("JS: {}", &js);
    assert!(js.contains("Promise.allSettled("), "expected Promise.allSettled, got: {}", js);
}

use boa_engine::{Context, Source};

fn eval_async(program: &str) -> Option<String> {
    let mut context = Context::default();
    let wrapped = format!("var __out;\n{}\n__probe2();", program);
    context.eval(Source::from_bytes(&wrapped)).unwrap();
    for _ in 0..100 {
        context.run_jobs();
        let v = context.eval(Source::from_bytes("typeof __out !== 'undefined' ? __out : undefined")).unwrap();
        if !v.is_undefined() {
            return v.as_string().map(|s| s.to_std_string().unwrap());
        }
    }
    None
}

#[test]
fn test_promise_all_and_race_execute_in_boa() {
    let all_js = eval_async("async function __probe2() { const r = await Promise.all([Promise.resolve(1), Promise.resolve(2)]); __out = JSON.stringify(r); }");
    assert_eq!(all_js, Some("[1,2]".to_string()));

    let race_js = eval_async("async function __probe2() { const r = await Promise.race([Promise.resolve('fast'), Promise.resolve('slow')]); __out = r; }");
    assert_eq!(race_js, Some("fast".to_string()));
}
