# Spec: fetch()

## Goal
`fetch(url)` in #[to_js] code transpiles to the native `fetch(url)` with no
special-casing, and works the way `XMLHttpRequest` already does in the sample.

## Requirements
1. `fetch(url: &str)` returns `Promise<Response>`; free-function call passes
   through verbatim.
2. `fetch(url).await` transpiles to awaiting the native promise; `.await?`
   generates the async IIFE try/catch pattern (same as other awaited calls).
3. The returned Response supports `.json()` / `.text()` as awaited calls,
   e.g. `let data = fetch(u).await?.json().await?;` — method calls pass through.
4. No runtime shim: generated JS calls the real browser `fetch` (never the
   stub; the stub exists only for Rust-side type-checking/tests).
5. A `mojes-sample` demo page shows `fetch()` end-to-end against the demo
   server (`/api/demo` route returning JSON), including error path → console.

## Non-goals
- Request/Response construction from Rust, fetch options objects, abort.
- Server-side fetch stubbing (stub keeps existing println behavior).

## Verification
- mojes-mojo test: transpile `async fn` calling fetch; assert output contains
  `fetch(`, `await`, `try`, `catch`.
- mojes-sample: run server, hit the fetch demo button, check console output.
