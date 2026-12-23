//! Public boundary của crate và nơi re-export các API mà crate khác được phép dùng. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
pub mod deepinfra;
/// Module `layout` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod layout;
/// Module `pipeline` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod pipeline;
/// Module `postprocess` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod postprocess;
/// Module `recognition` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod recognition;

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::pipeline::{
        DetectionOutput, OcrReport, RecognitionOutput, TextRegion, resolve_dictionary_path,
        validate_detection_output,
    };
    use std::path::Path;

    use super::postprocess::{
        BinaryComponent, component_to_box, map_box_to_original, resize_for_detection,
    };
    use super::recognition::{decode_ctc, preprocess_recognition};

    // Hàm `dictionary_defaults_to_ppocr_file_beside_recognizer` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `dictionary_defaults_to_ppocr_file_beside_recognizer` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn dictionary_defaults_to_ppocr_file_beside_recognizer() {
        let path = resolve_dictionary_path(None, Path::new("models/rec.onnx"));

        assert_eq!(path, Path::new("models/ppocr_keys_v1.txt"));
    }

    // Hàm `explicit_dictionary_path_is_preserved` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `explicit_dictionary_path_is_preserved` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn explicit_dictionary_path_is_preserved() {
        let path = resolve_dictionary_path(
            Some(Path::new("custom/dictionary.txt")),
            Path::new("models/rec.onnx"),
        );

        assert_eq!(path, Path::new("custom/dictionary.txt"));
    }

    // Hàm `detector_resize_preserves_aspect_ratio_and_respects_max_side` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `detector_resize_preserves_aspect_ratio_and_respects_max_side` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn detector_resize_preserves_aspect_ratio_and_respects_max_side() {
        assert_eq!(resize_for_detection(2_000, 1_000, 960), (960, 480));
        assert_eq!(resize_for_detection(1_000, 2_000, 960), (480, 960));
        assert_eq!(resize_for_detection(640, 480, 960), (640, 480));
    }

    // Hàm `detector_component_box_uses_exclusive_right_and_bottom_edges` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `detector_component_box_uses_exclusive_right_and_bottom_edges` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn detector_component_box_uses_exclusive_right_and_bottom_edges() {
        let component = BinaryComponent {
            x0: 4,
            y0: 8,
            x1: 6,
            y1: 10,
            score: 0.9,
        };

        assert_eq!(
            component_to_box(component),
            [[4.0, 8.0], [7.0, 8.0], [7.0, 11.0], [4.0, 11.0]]
        );
    }

    // Hàm `detector_box_is_mapped_back_to_original_coordinates` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `detector_box_is_mapped_back_to_original_coordinates` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn detector_box_is_mapped_back_to_original_coordinates() {
        let mapped = map_box_to_original(
            [[48.0, 24.0], [240.0, 24.0], [240.0, 72.0], [48.0, 72.0]],
            0.5,
            0.5,
            2_000,
            1_000,
        );

        assert_eq!(
            mapped,
            [[96.0, 48.0], [480.0, 48.0], [480.0, 144.0], [96.0, 144.0]]
        );
    }

    // Hàm `detector_box_coordinates_are_clamped_to_original_image_bounds` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `detector_box_coordinates_are_clamped_to_original_image_bounds` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn detector_box_coordinates_are_clamped_to_original_image_bounds() {
        let mapped = map_box_to_original(
            [
                [-20.0, -10.0],
                [2_100.0, -10.0],
                [2_100.0, 1_100.0],
                [-20.0, 1_100.0],
            ],
            1.0,
            1.0,
            2_000,
            1_000,
        );

        assert_eq!(
            mapped,
            [
                [0.0, 0.0],
                [2_000.0, 0.0],
                [2_000.0, 1_000.0],
                [0.0, 1_000.0]
            ]
        );
    }

    // Hàm `recognition_preprocessing_produces_nchw_48_by_320_tensor` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `recognition_preprocessing_produces_nchw_48_by_320_tensor` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn recognition_preprocessing_produces_nchw_48_by_320_tensor() {
        let crop = image::RgbImage::from_pixel(16, 8, image::Rgb([255, 0, 128]));
        let tensor = preprocess_recognition(&crop).expect("recognition preprocessing");

        assert_eq!(tensor.shape(), &[1, 3, 48, 320]);
        assert!((tensor[[0, 0, 0, 0]] - 1.0).abs() < 0.01);
        assert!((tensor[[0, 1, 0, 0]] + 1.0).abs() < 0.01);
        assert!((tensor[[0, 2, 0, 0]] - (128.0 / 127.5 - 1.0)).abs() < 0.01);
    }

    // Hàm `ctc_decoder_collapses_repeated_tokens_and_blanks` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `ctc_decoder_collapses_repeated_tokens_and_blanks` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn ctc_decoder_collapses_repeated_tokens_and_blanks() {
        let dictionary = ["", "a", "ễ"];
        let logits = vec![
            vec![9.0, 1.0, 0.0],
            vec![0.0, 9.0, 1.0],
            vec![0.0, 9.0, 1.0],
            vec![9.0, 1.0, 0.0],
            vec![0.0, 1.0, 9.0],
        ];

        let decoded = decode_ctc(&logits, &dictionary).expect("decode CTC output");

        assert_eq!(decoded.text, "aễ");
        assert!(decoded.confidence > 0.8);
    }

    // Hàm `invalid_detector_output_shape_is_rejected` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `invalid_detector_output_shape_is_rejected` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn invalid_detector_output_shape_is_rejected() {
        let output = DetectionOutput {
            shape: vec![1, 32],
            values: vec![0.0; 32],
        };

        let error = validate_detection_output(&output).expect_err("invalid shape must fail");

        assert!(error.to_string().contains("detector output"));
    }

    // Hàm `report_serialization_contains_dimensions_regions_and_timings` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `report_serialization_contains_dimensions_regions_and_timings` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn report_serialization_contains_dimensions_regions_and_timings() {
        let report = OcrReport {
            image_width: 1_200,
            image_height: 800,
            text: "Tổng cộng".into(),
            regions: vec![TextRegion {
                box_points: [[10.0, 20.0], [200.0, 20.0], [200.0, 60.0], [10.0, 60.0]],
                text: "Tổng cộng".into(),
                confidence: 0.97,
            }],
            timings_ms: [("detection".into(), 12.5), ("recognition".into(), 8.25)]
                .into_iter()
                .collect(),
            layout: None,
        };

        let json = report.to_json().expect("serialize OCR report");

        assert!(json.contains("\"image_width\":1200"));
        assert!(json.contains("\"text\":\"Tổng cộng\""));
        assert!(json.contains("\"confidence\":0.97"));
        assert!(json.contains("\"detection\":12.5"));
    }

    // Hàm `pipeline_orders_regions_top_to_bottom_then_left_to_right` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `pipeline_orders_regions_top_to_bottom_then_left_to_right` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn pipeline_orders_regions_top_to_bottom_then_left_to_right() {
        let output = vec![
            RecognitionOutput {
                region: TextRegion {
                    box_points: [[100.0, 80.0], [140.0, 80.0], [140.0, 100.0], [100.0, 100.0]],
                    text: "B".into(),
                    confidence: 0.9,
                },
                source_index: 1,
            },
            RecognitionOutput {
                region: TextRegion {
                    box_points: [[10.0, 20.0], [50.0, 20.0], [50.0, 40.0], [10.0, 40.0]],
                    text: "A".into(),
                    confidence: 0.9,
                },
                source_index: 0,
            },
        ];

        let ordered = super::pipeline::order_recognition_results(output);

        assert_eq!(
            ordered
                .iter()
                .map(|item| item.region.text.as_str())
                .collect::<Vec<_>>(),
            ["A", "B"]
        );
    }
}
