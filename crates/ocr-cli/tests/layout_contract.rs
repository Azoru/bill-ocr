//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use image::{DynamicImage, Rgb, RgbImage};
use ocr_cli::layout::{
    LayoutModelOutput, associate_ocr_regions, layout_label, postprocess_layout, preprocess_layout,
    validate_layout_output,
};
use ocr_cli::pipeline::{OcrReport, TextRegion};

// Hàm `layout_preprocessing_produces_800_square_nchw_tensor_with_unit_scaling` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `layout_preprocessing_produces_800_square_nchw_tensor_with_unit_scaling` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn layout_preprocessing_produces_800_square_nchw_tensor_with_unit_scaling() {
    let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(20, 10, Rgb([255, 64, 0])));

    let tensor = preprocess_layout(&image);

    assert_eq!(tensor.shape(), &[1, 3, 800, 800]);
    assert_eq!(tensor[[0, 0, 0, 0]], 1.0);
    assert!((tensor[[0, 1, 0, 0]] - 64.0 / 255.0).abs() < 0.001);
    assert_eq!(tensor[[0, 2, 0, 0]], 0.0);
}

// Hàm `layout_output_validation_rejects_mismatched_model_shapes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `layout_output_validation_rejects_mismatched_model_shapes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn layout_output_validation_rejects_mismatched_model_shapes() {
    let output = LayoutModelOutput {
        logits_shape: vec![1, 2, 25],
        logits: vec![0.0; 49],
        boxes_shape: vec![1, 2, 4],
        boxes: vec![0.0; 8],
        order_shape: vec![1, 2, 2],
        order_logits: vec![0.0; 4],
    };

    let error = validate_layout_output(&output).expect_err("invalid layout output must fail");

    assert!(error.contains("logits"));
}

// Hàm `layout_postprocessing_selects_labels_filters_confidence_and_maps_boxes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `layout_postprocessing_selects_labels_filters_confidence_and_maps_boxes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn layout_postprocessing_selects_labels_filters_confidence_and_maps_boxes() {
    let mut logits = vec![0.0; 2 * 25];
    logits[22] = 8.0;
    logits[25 + 21] = 0.1;
    let output = LayoutModelOutput {
        logits_shape: vec![1, 2, 25],
        logits,
        boxes_shape: vec![1, 2, 4],
        boxes: vec![0.5, 0.5, 0.4, 0.2, 0.2, 0.2, 0.1, 0.1],
        order_shape: vec![1, 2, 2],
        order_logits: vec![0.0; 4],
    };

    let regions = postprocess_layout(&output, 1_000, 500, 0.5).expect("layout postprocessing");

    assert_eq!(regions.len(), 1);
    assert_eq!(regions[0].label, "text");
    assert_eq!(
        regions[0].box_points,
        [
            [300.0, 200.0],
            [700.0, 200.0],
            [700.0, 300.0],
            [300.0, 300.0]
        ]
    );
}

// Hàm `layout_reading_order_is_applied_to_regions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `layout_reading_order_is_applied_to_regions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn layout_reading_order_is_applied_to_regions() {
    let mut logits = vec![0.0; 2 * 25];
    logits[22] = 8.0;
    logits[25 + 22] = 8.0;
    let output = LayoutModelOutput {
        logits_shape: vec![1, 2, 25],
        logits,
        boxes_shape: vec![1, 2, 4],
        boxes: vec![0.7, 0.7, 0.2, 0.1, 0.2, 0.2, 0.2, 0.1],
        order_shape: vec![1, 2, 2],
        order_logits: vec![0.0, -8.0, 8.0, 0.0],
    };

    let regions = postprocess_layout(&output, 1_000, 1_000, 0.5).expect("layout order");

    assert_eq!(
        regions
            .iter()
            .map(|region| region.order)
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert!(regions[0].box_points[0][0] < regions[1].box_points[0][0]);
}

// Hàm `ocr_regions_are_associated_with_containing_layout_region` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `ocr_regions_are_associated_with_containing_layout_region` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn ocr_regions_are_associated_with_containing_layout_region() {
    let output = LayoutModelOutput {
        logits_shape: vec![1, 1, 25],
        logits: {
            let mut values = vec![0.0; 25];
            values[21] = 8.0;
            values
        },
        boxes_shape: vec![1, 1, 4],
        boxes: vec![0.5, 0.5, 0.8, 0.6],
        order_shape: vec![1, 1, 1],
        order_logits: vec![0.0],
    };
    let mut regions = postprocess_layout(&output, 1_000, 1_000, 0.5).expect("layout region");
    let text = vec![TextRegion {
        box_points: [
            [300.0, 300.0],
            [700.0, 300.0],
            [700.0, 400.0],
            [300.0, 400.0],
        ],
        text: "Tổng cộng".into(),
        confidence: 0.98,
    }];

    associate_ocr_regions(&mut regions, &text);

    assert_eq!(regions[0].text.as_deref(), Some("Tổng cộng"));
}

// Hàm `layout_labels_include_pp_doclayout_v3_table_class` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `layout_labels_include_pp_doclayout_v3_table_class` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn layout_labels_include_pp_doclayout_v3_table_class() {
    assert_eq!(layout_label(21), Some("table"));
    assert_eq!(layout_label(25), None);
}

// Hàm `report_serialization_includes_optional_layout_regions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `report_serialization_includes_optional_layout_regions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn report_serialization_includes_optional_layout_regions() {
    let output = LayoutModelOutput {
        logits_shape: vec![1, 1, 25],
        logits: {
            let mut values = vec![0.0; 25];
            values[22] = 8.0;
            values
        },
        boxes_shape: vec![1, 1, 4],
        boxes: vec![0.5, 0.5, 0.8, 0.6],
        order_shape: vec![1, 1, 1],
        order_logits: vec![0.0],
    };
    let layout = postprocess_layout(&output, 1_000, 1_000, 0.5).expect("layout region");
    let report = OcrReport::with_layout(1_000, 1_000, "Tổng cộng".into(), vec![], layout);

    let json = report.to_json().expect("serialize layout report");

    assert!(json.contains("\"layout\""));
    assert!(json.contains("\"label\":\"text\""));
}
