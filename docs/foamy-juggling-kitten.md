# Context

`ocr-cli` contains two independent OCR experiments:

- local PP-OCRv6 text detection/recognition, optionally combined with PP-DocLayoutV3;
- a DeepInfra vision backend using the Rust `async-openai` crate and DeepInfra's OpenAI-compatible API.

The DeepInfra backend targets `Qwen/Qwen3-VL-30B-A3B-Instruct` and requests strict structured output for Vietnamese invoices and related documents. It is intentionally isolated to `ocr-cli`; it does not change the desktop UI or the reusable `ocr` job crate. Ordinary tests do not make network requests or require model downloads.

The local PP-OCRv6/PP-DocLayoutV3 assets remain external to the repository. The PP-DocLayoutV3 `.onnx.data` sidecar must stay beside its `.onnx` file.

# Recommended approach

1. Add a new `crates/ocr-cli` binary crate and register it in the workspace. Keep ONNX Runtime, image decoding, CLI parsing, and serialization dependencies isolated from the reusable `ocr` state-machine crate.
2. Define explicit CLI arguments:
   - `--det-model <path>`
   - `--rec-model <path>`
   - `--image <path>`
   - optional thresholds/limits only where required by PP-OCRv6 postprocessing
   - output mode supporting text plus JSON diagnostics by default
3. Implement a small pipeline module with named stages:
   - decode the input image and retain original dimensions;
   - preprocess detector input in PaddleOCR-compatible NCHW float format and normalization;
   - execute the detector through `ort` and inspect the model output shape rather than assuming a single fixed output layout;
   - apply DB-style segmentation postprocessing to obtain ordered quadrilateral/text regions, map them to original-image coordinates, and filter by score;
   - crop/rectify each detected region, resize/pad to the PP-OCRv6 recognition shape (`3 x 48 x 320` convention), normalize, and run the recognizer;
   - decode CTC output with the PP-OCRv6 character dictionary supplied as an explicit CLI path or a documented default adjacent to the models;
   - return regions, recognized text, confidence, and per-stage timings.
4. Add unit tests for pure preprocessing, coordinate scaling, CTC decoding, output-shape validation, and JSON serialization using small synthetic tensors. Do not require model downloads for ordinary tests.
5. Add an end-to-end CLI smoke test that is opt-in/ignored unless both model files and a fixture image are supplied, documenting the exact command and expected output shape. Keep downloaded models outside source-controlled paths and do not commit model binaries.
6. Keep the existing `ocr` public API unchanged initially. The CLI should produce an `ocr::OcrResult`-compatible final text only at its boundary; integration with `OcrJob` belongs to a later change.

# Critical files

- `Cargo.toml` — register `crates/ocr-cli` and add shared dependency versions/features for `ort`, `image`, `clap`, `serde`, and `serde_json`.
- `crates/ocr-cli/Cargo.toml` — define the binary crate dependencies and ONNX Runtime feature configuration.
- `crates/ocr-cli/src/main.rs` — parse arguments, initialize the pipeline, print text and JSON, and return actionable errors.
- `crates/ocr-cli/src/pipeline.rs` — detector/recognizer sessions, preprocessing, postprocessing, cropping, decoding, and result types.
- `crates/ocr-cli/src/postprocess.rs` — DB contour/box extraction, score filtering, coordinate restoration, and crop ordering.
- `crates/ocr-cli/src/recognition.rs` — recognition preprocessing and PP-OCRv6 dictionary/CTC decoding.
- `crates/ocr-cli/src/lib.rs` or module tests — pure transformation tests and reusable CLI internals.
- `crates/ocr/src/model.rs` / `crates/ocr/src/lib.rs` — only if a narrow result conversion is needed; avoid changing the existing state machine unnecessarily.

External references to implement against:
- [PP-OCRv6 medium detector config](https://github.com/PaddlePaddle/PaddleOCR/blob/main/configs/det/PP-OCRv6/PP-OCRv6_medium_det.yml)
- [PP-OCRv6 medium recognizer config](https://github.com/PaddlePaddle/PaddleOCR/blob/main/configs/rec/PP-OCRv6/PP-OCRv6_medium_rec.yml)
- [PaddleOCR ONNX model repositories](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_det_onnx) and [recognizer repository](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx)
- [ONNX Runtime Rust `ort` session API](https://docs.rs/ort/latest/ort/session/struct.Session.html)

# Verification

- Before production implementation, write the focused unit tests first and pause for review according to `CLAUDE.md`.
- Run `cargo test -p ocr-cli` for pure pipeline tests and `cargo clippy -p ocr-cli --all-targets -- -D warnings`.
- Build and run the CLI with real model paths and an existing invoice image, for example:
  `cargo run -p ocr-cli -- --det-model <det.onnx> --rec-model <rec.onnx> --image <invoice.jpg>`
  The dictionary defaults to `ppocr_keys_v1.txt` beside the recognizer; pass `--dictionary <path>` to override it.
- Run the opt-in smoke test with local files:
  `OCR_CLI_DET_MODEL=<det.onnx> OCR_CLI_REC_MODEL=<rec.onnx> OCR_CLI_IMAGE=<invoice.jpg> cargo test -p ocr-cli --test real_model_smoke -- --ignored`
- Verify output contains final recognized text plus JSON regions, confidence values, dimensions, and stage timings; report model/runtime errors without hiding them.
- Run affected workspace tests and review the diff against `CLAUDE.md` and `docs/design.md`. Do not mark the task complete unless the touched crate tests and Clippy pass; an unavailable real-model smoke test must be reported separately from unit-test results.
