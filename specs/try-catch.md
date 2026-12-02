# Spec: try/catch/finally

## Goal
Rust `?` on a non-await expression still produces the error-check IIFE
(existing behavior, unchanged); ADD `finally`-style cleanup for the await
path. Keep wire format `{ error: e }`.

## Requirements
1. Non-await `expr?` — unchanged (IIFE with .error check).
2. Awaitable `.await?` — emits async IIFE with try/catch; ADD an optional
   `finally` by supporting a cleanup callback parameter is NOT part of Rust
   syntax, so spec defines: the generated try block emits `finally { ... }`
   only when followed by an inline cleanup call (see notes).
3. Explicit `finally` is a no-op at the transpile level (no Rust syntax);
   instead this spec records the coverage gap and the agreed behavior:
   await path generates try/catch/finally where finally is empty by default.
4. `panic!`/`unreachable!`/`assert!` may remain untranspiled; document this.

## Non-goals
- User-defined try/catch blocks (Rust has none).
- `finally` with user cleanup code (needs new syntax — no Rust syntax exists).

## Verification
- Existing test_try_catch tests keep passing unchanged.
- One new test: await `?` path now emits `finally` (empty) after the catch.
- mojes-sample demo unchanged; demo already exercises fetch errors.
