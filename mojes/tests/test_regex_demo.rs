use mojes_derive::to_js;
use mojes_dom_api::*;

#[to_js]
fn regex_demo(text: &str) -> String {
    let regex = Regex::new("-");
    regex.replace_all(text, "_")
}

#[test]
fn regex_demo_compiles() {
    let all = JS.join("\n");
    assert!(all.contains("new RegExp("), "missing RegExp: {}", all);
    assert!(all.contains(".replace("), "missing .replace: {}", all);
    assert!(all.contains("function regex_demo("), "missing regex_demo: {}", all);
}
