use mojes_derive::to_js;
use mojes_dom_api::*;

#[to_js]
async fn fetch_probe(url: &str) {
    let response = fetch(url).await;
    console.log(&format!("status: {}", response.status));
}

#[test]
fn js_contains_async_fetch_probe() {
    let all = JS.join("\n");
    println!("\n=== JS ===\n{}\n=== END ===", &all);
    assert!(
        all.contains("async function fetch_probe("),
        "expected async function fetch_probe in JS, got: {}",
        all
    );
    assert!(all.contains("await fetch(url)"), "expected await fetch(url), got: {}", all);
}
