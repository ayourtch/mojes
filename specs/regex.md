# Spec: minimal regex support

## Goal
Rust code can express small, common JS RegExp operations and get real JS regex
literals (not hand-rolled string helpers) in the generated output.

## Requirements
1. `Regex::new(s)` in transpiled code emits `new RegExp(s)` — requires a
   Rust stub in mojes-dom-api named `Regex` with `new(pattern: &str) -> Regex`
   and `replace_all(&self, text: &str, replacement: &str) -> String`.
2. `regex.replace_all(text, repl)` emits `regex.replace(regex_str, replacement)`
   where regex_str is the plain literal with the configured flags — minimal:
   support simple patterns only (no full JS regex engine).
3. `regex.is_match(text)` / `regex.matches(text)` emit
   `regex.test(text)` / `regex.exec(text)` passthrough (method names pass through).
4. No new syntax surface: these are method calls on a stub-struct type, so
   they compose with existing general-method support.

## Non-goals
- Full regex engine semantics (groups, backreferences, lookaheads) — pass
  through to native JS RegExp, which is the spec of record.
- Rust `regex` crate interop.

## Verification
- mojes-mojo test: transpile `Regex::new("-").replace_all(text, "_")` and eval
  in boa with a stub `RegExp`; assert the JS uses `RegExp` and the pattern.
- mojes-sample demo: replace `-` with `_` in a sample string, via the DOM.
