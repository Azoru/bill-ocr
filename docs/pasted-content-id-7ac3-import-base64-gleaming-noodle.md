# Context

`crates/ocr-cli` currently contains the local PaddleOCR/PP-StructureV3 experiment. The requested change is to add a second, independent OCR backend that sends a local image to DeepInfra through the Rust `async-openai` crate, using DeepInfra's OpenAI-compatible endpoint and the model `Qwen/Qwen3-VL-30B-A3B-Instruct`. This is an experiment in `ocr-cli` only; it must not change the desktop UI or the reusable `ocr` job crate yet.

The working tree also contains an interrupted PP-StructureV3 integration. Before adding the backend, the implementation must be brought back to a compiling state without discarding the already-added layout contract/tests.

# Recommended approach

1. Inspect and stabilize the interrupted `ocr-cli` PP-StructureV3 changes first. Complete missing report initializers, compile the existing layout contract, and preserve the optional layout behavior and OCR-only path. Do not download models or put credentials in the repository.
2. Add `async-openai` as an `ocr-cli` dependency and create a focused DeepInfra module, preferably `crates/ocr-cli/src/deepinfra.rs`:
   - define constants for `https://api.deepinfra.com/v1/openai` and `Qwen/Qwen3-VL-30B-A3B-Instruct`;
   - build an OpenAI-compatible client from `DEEPINFRA_API_KEY` without logging or serializing the key;
   - read the local image, infer a supported MIME type, base64-encode it, and construct a multimodal chat request with a `data:<mime>;base64,...` image URL;
   - expose an async function returning the model's text and a small serializable response/report type suitable for CLI diagnostics;
   - convert missing key, unsupported image type, file-read, request, and API response errors into actionable local errors without leaking the secret.
3. Extend the CLI with an explicit backend selection rather than silently replacing PaddleOCR. Keep the current PaddleOCR arguments working and add a DeepInfra mode with the image, optional model override, and optional prompt; use a Tokio runtime at the binary boundary to await the `async-openai` request. The DeepInfra path should not require local detector/recognizer/layout model paths.
4. Write tests before production changes for pure behavior: DeepInfra endpoint/model defaults, MIME detection, data-URL construction, missing/invalid configuration, JSON serialization, and argument/backend selection. Add an ignored integration smoke test that requires `DEEPINFRA_API_KEY` and `OCR_CLI_IMAGE`, calls the real endpoint, and asserts non-empty text plus timing/report fields. Never place a real token in fixtures, logs, source, or documentation.
5. Document the DeepInfra command, required environment variable, endpoint, default model, prompt behavior, and ignored smoke-test command in `docs/foamy-juggling-kitten.md` or a dedicated `ocr-cli` backend section. Explicitly state that DeepInfra is an alternative experiment alongside local PaddleOCR and that ordinary tests do not make network calls.
6. After the tests are reviewed and implementation is approved, implement the smallest production change. Run the touched-crate tests, Clippy with `-D warnings`, and formatting. Run the ignored DeepInfra smoke test only when the user supplies the environment and report network/API availability separately from local test results.

# Critical files

- `crates/ocr-cli/src/lib.rs` — export the DeepInfra module and retain existing layout module wiring.
- `crates/ocr-cli/src/deepinfra.rs` — new async-openai client, request construction, response/error types, and pure helpers.
- `crates/ocr-cli/src/main.rs` — backend selection, DeepInfra arguments, and async runtime boundary.
- `crates/ocr-cli/src/pipeline.rs` — repair/stabilize interrupted PP-StructureV3 report and optional layout integration only where required for compilation.
- `crates/ocr-cli/Cargo.toml` and workspace dependency declarations — add `async-openai` and the minimal runtime feature required by the CLI.
- `crates/ocr-cli/tests/deepinfra_contract.rs` — tests-first contract for request construction and serialization.
- `crates/ocr-cli/tests/deepinfra_smoke.rs` or `tests/real_model_smoke.rs` — ignored real endpoint test using environment variables only.
- `docs/foamy-juggling-kitten.md` — document both local PaddleOCR and DeepInfra experimental backends.

# Verification

- First run the new contract tests and existing `cargo test -p ocr-cli` after the tests are added; ordinary tests must not access the network or require model files.
- After implementation, run `cargo test -p ocr-cli`, `cargo clippy -p ocr-cli --all-targets -- -D warnings`, and `cargo fmt -p ocr-cli -- --check`.
- Run the PaddleOCR CLI without `--layout-model` to verify the existing OCR-only path remains functional, and with layout only when external ONNX assets are available.
- Run the DeepInfra CLI with `DEEPINFRA_API_KEY` and a local image using the OpenAI-compatible endpoint, then verify JSON contains the selected backend/model, non-empty text, image metadata, and stage timing. Run the ignored smoke test only with the user's authorized token and report any unavailable network/API separately.
