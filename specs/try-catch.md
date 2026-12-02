# Spec: try/catch/finally

## Goal
Rust `?` (both sync and await positions) transpiles to JavaScript that
behaves like the Rust wire format: `{ ok: value }` on success, `{ error: e }`
on failure, with a real try/catch around await expressions.

## Requirements
1. Non-await `expr?` — emits an IIFE that checks `.error` and returns
   `_temp` on failure, else returns `_temp.ok` (unchanged, keep test).
2. Await `.await?` — emits an awaited async IIFE wrapping
   `try { return await expr; } catch (e) { return { error: e }; }`
   (kept; "finally" has no Rust syntax, so no finally block is emitted —
   recorded here as the explicit non-goal instead of a no-op footgun).
3. The generated await IIFE must be awaited by the enclosing async function
   (fixed in commit 881230c; regression test test_fetch_await).

## Non-goals
- `finally` blocks (no Rust syntax).
- User-defined try/catch blocks (Rust has none).
- panic!/unreachable!/assert! transpilation (may remain untranspiled).

## Verification
- test_try_catch: sync non-await path generates error-check IIFE (no try).
- test_try_catch: await path generates async IIFE with try/catch.
- test_try_catch_exec: await-try JS executes in boa (success path returns
  the value; JS failure path returns { error: e }).
