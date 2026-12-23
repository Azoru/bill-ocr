# Context

`ocr-cli` currently runs PP-OCRv6 text detection and CTC recognition only. The requested change is to add the Layout + OCR portion of PP-StructureV3: run PP-DocLayoutV3 on the same local document image, preserve the existing OCR text output, and emit layout regions with labels, confidence, coordinates, and reading order in the JSON report. The selected output remains human-readable text plus structured JSON. The layout assets are not present yet under `~/Documents/ppocr-assets`; they must be downloaded outside the repository.

The layout model will be the available ONNX export `PP-DocLayoutV3.onnx` with its required sidecar `PP-DocLayoutV3.onnx.data`, stored together under `~/Documents/ppocr-assets/layout/`. The sidecar must remain beside the ONNX file because the graph references it relatively. The model contract to implement is input `pixel_values` `[1, 3, 800, 800]` float32, normalized by `1/255` with zero mean/unit standard deviation, and outputs `logits` `[1, 300, 25]`, `pred_boxes` `[1, 300, 4]`, `out_masks`, and `order_logits` `[1, 300, 300]`.

# Recommended approach

1. Download the layout ONNX file and sidecar into a new, repository-external `~/Documents/ppocr-assets/layout/` directory, retaining the exact filenames and verifying that both files exist before using them. Do not add model binaries to git. Use the 25-class PP-DocLayoutV3 label map in code and keep the model path explicit in the CLI.
2. Add a focused layout module, preferably `crates/ocr-cli/src/layout.rs`, containing:
   - 800x800 RGB/NCHW preprocessing;
   - output tensor shape validation and extraction from `ort`;
   - sigmoid class scoring, per-query class selection, confidence filtering, and normalized `cx, cy, width, height` to original-image box conversion;
   - reading-order decoding from the retained `order_logits` submatrix;
   - serializable `LayoutRegion`/`LayoutOutput` types with class ID, label, confidence, box, and order index.
3. Extend `OcrPipeline` to load an optional layout session and run it on the original image. Keep PP-OCRv6 detection/recognition as the source of text regions. Associate OCR regions to layout regions by geometric containment/maximum overlap and include the resulting text in each layout region without changing the existing OCR text boundary. Do not force a layout model when the user does not pass `--layout-model`, preserving the current OCR-only command.
4. Extend `OcrReport` and JSON serialization with an optional layout collection and stage timing. Add CLI arguments for `--layout-model` and a layout confidence threshold, using a default suitable for diagnostics and clamping it to `[0, 1]`. Keep detector and recognizer arguments/backward-compatible defaults unchanged.
5. Add tests before production implementation, then stop for review as required by `CLAUDE.md`. Pure tests must cover layout preprocessing shape/normalization, output shape rejection, sigmoid/class selection, box conversion/clamping, confidence filtering, reading-order decoding, OCR-to-layout association, and JSON serialization. Add an ignored real-model smoke test that takes `OCR_CLI_LAYOUT_MODEL`, `OCR_CLI_DET_MODEL`, `OCR_CLI_REC_MODEL`, `OCR_CLI_IMAGE`, and the existing dictionary path; assert that layout and OCR report fields/timings are populated.
6. Document the asset download locations, the full CLI command, optional layout behavior, and the ignored smoke-test command in `docs/foamy-juggling-kitten.md`. Explicitly note that the ONNX export is an external layout asset and that the `.onnx.data` file must stay adjacent to the model.

# Critical files

- `crates/ocr-cli/src/main.rs` — add layout model/threshold arguments and initialize the optional layout stage.
- `crates/ocr-cli/src/pipeline.rs` — own the optional layout session, orchestrate layout + OCR, extend `OcrReport`, and preserve OCR-only behavior.
- `crates/ocr-cli/src/layout.rs` — new layout preprocessing, output validation, postprocessing, labels, reading order, and association helpers.
- `crates/ocr-cli/src/lib.rs` — export the layout module and add focused pure tests or test module wiring.
- `crates/ocr-cli/tests/real_model_smoke.rs` — extend the ignored local-model smoke test.
- `docs/foamy-juggling-kitten.md` — document layout assets, command, output, and verification.
- `Cargo.toml` / `crates/ocr-cli/Cargo.toml` — change only if an existing dependency is insufficient; prefer the current `ort`, `image`, `ndarray`, `serde`, and `serde_json` dependencies.

# Verification

- After tests are reviewed and implementation is approved, run `cargo test -p ocr-cli` and ensure ordinary tests require no model downloads.
- Run `cargo clippy -p ocr-cli --all-targets -- -D warnings` and `cargo fmt -p ocr-cli -- --check`.
- Run the CLI without `--layout-model` against the existing PP-OCRv6 assets to confirm the OCR-only path remains functional.
- Run with the downloaded layout asset:
  `cargo run -p ocr-cli -- --det-model ~/Documents/ppocr-assets/det/PP-OCRv6_det_medium.onnx --rec-model ~/Documents/ppocr-assets/rec/PP-OCRv6_rec_medium.onnx --dictionary ~/Documents/ppocr-assets/dict/ppocrv6_dict.txt --layout-model ~/Documents/ppocr-assets/layout/PP-DocLayoutV3.onnx --image data/images/attachment-8943f70201c88fe3.jpg`
- Run the ignored end-to-end smoke test with all model paths and verify JSON contains layout labels, confidence, boxes, reading order, associated OCR text, image dimensions, and stage timings. Report separately if the external download or real-model runtime is unavailable.

# References

- PP-StructureV3 documentation: https://www.paddleocr.ai/latest/en/version3.x/pipeline_usage/PP-StructureV3.html
- Layout analysis documentation: https://www.paddleocr.ai/latest/en/version3.x/module_usage/layout_analysis.html
- PP-DocLayoutV3 ONNX export and model contract: https://huggingface.co/Bei0001/PP-DocLayoutV3-ONNX
- ONNX reading-order reference implementation: https://github.com/xulihang/PP_DocLayout_ONNX/blob/main/pp_doclayout_v3_order_infer.py
