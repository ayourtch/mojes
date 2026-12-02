# Spec: Promise.all / race / allSettled

## Goal
Rust code can call `Promise::all(vec![p1, p2])` and friends, transpiling to
the native `Promise.all([...])` (and `.race`, `.allSettled`).

## Requirements
1. `Promise::all(Vec<Promise>)` / `Promise::race(Vec<Promise>)` /
   `Promise::all_settled(Vec<Promise>)` (method names snake_case; `all_settled`
   already maps to `allSettled`) emit the native static call.
2. Arrays passed as the argument become JS arrays (`Vec::new()` already → `[]`).
3. Awaiting the result transpiles via the existing `.await` IIFE.
4. Existing behavior (`Promise::resolve`, `Promise::reject`) unchanged.

## Non-goals
- `Promise.any` / `finally` handling beyond native passthrough.
- Polyfills.

## Verification
- mojes-mojo test: transpile `Promise::all(vec![a, b])`; assert JS contains
  `Promise.all(`.
- test_promise_methods.rs extended: evaluate transpiled JS in boa; assert
  the static call shape.
- mojes-sample demo: fetch two endpoints (or two setTimeout promises), await
  Promise.all, log combined results.
