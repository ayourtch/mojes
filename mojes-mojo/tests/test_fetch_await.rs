use mojes_mojo::*;
use syn::{parse_quote, Block};

#[test]
fn test_fetch_await_question_mark_awaits_iife() {
    // `fetch(url).await?` inside an async fn: the generated async IIFE
    // must be awaited, otherwise `response` is a Promise, not a Response.
    let block: Block = parse_quote! {
        {
            async fn fetch_data(url: String) -> String {
                let response = fetch(url).await?;
                let text = response.text().await?;
                text
            }
        }
    };
    let js = rust_block_to_js(&block);
    println!("JS: {}", &js);
    assert!(
        js.contains("await (async function") || js.contains("await (async function()"),
        "expected the await IIFE to be awaited, got: {}",
        js
    );
    assert!(
        js.contains("await fetch("),
        "expected await fetch inside the IIFE, got: {}",
        js
    );
}
