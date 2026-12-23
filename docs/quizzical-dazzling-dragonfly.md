# Context

The DeepInfra OCR CLI currently sends a non-streaming chat completion and has no temperature option. The user wants deterministic OCR by default and an optional streaming mode:

- Add a DeepInfra-only `--temperature` option, default `0.0`, valid from `0.0` through `2.0`.
- Add a boolean `--stream` flag, disabled by default.
- When streaming is enabled, print received text chunks immediately and also accumulate the full response, then parse/validate it and print the normal final report.
- Keep `--backend deepinfra` and `--deepinfra-model` unchanged.

The existing temporarily disabled subtotal computation must remain untouched.

# Recommended implementation

## Tests first

Add contract tests before production changes in `crates/ocr-cli/tests/deepinfra_contract.rs` and CLI unit tests in `crates/ocr-cli/src/main.rs` for:

- default temperature `0.0`;
- valid temperature boundaries `0.0` and `2.0` and rejection of values outside that range;
- `--stream` being absent by default and enabled when present;
- request configuration carrying the selected temperature and stream mode;
- streamed chunks being concatenated in order and emitted while they arrive, followed by the normal validated final report.

Keep the real API smoke test ignored and update it only to exercise the new configuration shape if necessary.

## Production changes

- `crates/ocr-cli/src/main.rs`
  - Add `--temperature` with default `0.0` and `--stream` as a boolean flag.
  - Pass both values to the DeepInfra runner.
  - Preserve the existing final report output and total-time display.

- `crates/ocr-cli/src/deepinfra.rs`
  - Extend `DeepInfraConfig` with validated temperature and stream settings, using explicit constants for the default and valid range.
  - Build the request with `temperature` and the selected stream mode.
  - Keep the current non-streaming path using `chat().create`.
  - Add a streaming path using `chat().create_stream`, consume SSE chunks in order, print each non-empty content delta immediately, accumulate the complete text, then reuse the existing JSON parse/finalization/report path.
  - Ensure streaming errors become `DeepInfraError::Request` and total timing still covers the complete operation.
  - Add a small internal abstraction/helper for response text extraction so non-streaming and streaming paths share validation and finalization without duplicating business logic.

- `crates/ocr-cli/Cargo.toml` / workspace dependency declarations only if required by the `async-openai` stream API (for example, a direct `futures-util` dependency for `StreamExt`).

## Verification

1. Run the new focused tests and confirm they fail before production implementation.
2. Implement the smallest production changes.
3. Run `cargo fmt` on touched `ocr-cli` files.
4. Run `cargo test -p ocr-cli`.
5. Run `cargo clippy -p ocr-cli --all-targets -- -D warnings`.
6. Run `cargo run -p ocr-cli -- --help` and verify `--temperature` and `--stream` are present with the expected defaults/semantics.
7. Do not run the ignored real DeepInfra smoke test unless explicitly requested; it calls the external API and may incur cost.
