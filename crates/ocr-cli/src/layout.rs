//! Tiền xử lý, hậu xử lý và ghép vùng layout từ model PP-DocLayout. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use image::{DynamicImage, imageops::FilterType};
use ndarray::Array4;
use serde::Serialize;

/// Hằng `LAYOUT_INPUT_SIZE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `LAYOUT_INPUT_SIZE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const LAYOUT_INPUT_SIZE: u32 = 800;
/// Hằng `LAYOUT_CLASS_COUNT` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `LAYOUT_CLASS_COUNT` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const LAYOUT_CLASS_COUNT: usize = 25;

// Hằng `LAYOUT_LABELS` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `LAYOUT_LABELS` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const LAYOUT_LABELS: [&str; LAYOUT_CLASS_COUNT] = [
    "abstract",
    "algorithm",
    "aside_text",
    "chart",
    "content",
    "display_formula",
    "document_title",
    "figure_title",
    "footer",
    "footer_image",
    "footnote",
    "formula_number",
    "header",
    "header_image",
    "image",
    "inline_formula",
    "number",
    "paragraph_title",
    "reference",
    "reference_content",
    "seal",
    "table",
    "text",
    "vertical_text",
    "vision_footnote",
];

/// Kiểu `LayoutModelOutput` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `LayoutModelOutput` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone)]
pub struct LayoutModelOutput {
    pub logits_shape: Vec<usize>,
    pub logits: Vec<f32>,
    pub boxes_shape: Vec<usize>,
    pub boxes: Vec<f32>,
    pub order_shape: Vec<usize>,
    pub order_logits: Vec<f32>,
}

/// Kiểu `LayoutRegion` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `LayoutRegion` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone, Serialize)]
pub struct LayoutRegion {
    pub class_id: usize,
    pub label: String,
    pub confidence: f32,
    pub box_points: [[f32; 2]; 4],
    pub order: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Hàm `layout_label` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `layout_label` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn layout_label(class_id: usize) -> Option<&'static str> {
    LAYOUT_LABELS.get(class_id).copied()
}

/// Hàm `preprocess_layout` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `preprocess_layout` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn preprocess_layout(image: &DynamicImage) -> Array4<f32> {
    let resized = image.resize_exact(LAYOUT_INPUT_SIZE, LAYOUT_INPUT_SIZE, FilterType::Lanczos3);
    let rgb = resized.to_rgb8();
    let mut tensor = Array4::zeros((1, 3, LAYOUT_INPUT_SIZE as usize, LAYOUT_INPUT_SIZE as usize));
    for y in 0..LAYOUT_INPUT_SIZE {
        for x in 0..LAYOUT_INPUT_SIZE {
            let pixel = rgb.get_pixel(x, y).0;
            for channel in 0..3 {
                tensor[[0, channel, y as usize, x as usize]] = f32::from(pixel[channel]) / 255.0;
            }
        }
    }
    tensor
}

/// Hàm `validate_layout_output` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `validate_layout_output` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn validate_layout_output(output: &LayoutModelOutput) -> Result<(), String> {
    if output.logits_shape.len() != 3
        || output.logits_shape[0] != 1
        || output.logits_shape[2] != LAYOUT_CLASS_COUNT
    {
        return Err(format!(
            "layout logits must have shape [1, queries, {LAYOUT_CLASS_COUNT}], got {:?}",
            output.logits_shape
        ));
    }
    let queries = output.logits_shape[1];
    if queries == 0 || output.logits.len() != queries * LAYOUT_CLASS_COUNT {
        return Err(format!(
            "layout logits shape {:?} does not match {} values",
            output.logits_shape,
            output.logits.len()
        ));
    }
    if output.boxes_shape != [1, queries, 4] || output.boxes.len() != queries * 4 {
        return Err(format!(
            "layout pred_boxes must have shape [1, {queries}, 4], got {:?} with {} values",
            output.boxes_shape,
            output.boxes.len()
        ));
    }
    if output.order_shape != [1, queries, queries] || output.order_logits.len() != queries * queries
    {
        return Err(format!(
            "layout order_logits must have shape [1, {queries}, {queries}], got {:?} with {} values",
            output.order_shape,
            output.order_logits.len()
        ));
    }
    Ok(())
}

/// Hàm `postprocess_layout` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `postprocess_layout` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn postprocess_layout(
    output: &LayoutModelOutput,
    image_width: u32,
    image_height: u32,
    confidence_threshold: f32,
) -> Result<Vec<LayoutRegion>, String> {
    validate_layout_output(output)?;
    if image_width == 0 || image_height == 0 {
        return Err("layout image dimensions must be non-zero".into());
    }

    let queries = output.logits_shape[1];
    let threshold = confidence_threshold.clamp(0.0, 1.0);
    let mut retained = Vec::new();
    for query in 0..queries {
        let class_start = query * LAYOUT_CLASS_COUNT;
        let class_scores = &output.logits[class_start..class_start + LAYOUT_CLASS_COUNT];
        let maximum = class_scores
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max);
        let denominator = class_scores
            .iter()
            .map(|value| (*value - maximum).exp())
            .sum::<f32>();
        let (class_id, score) = class_scores
            .iter()
            .copied()
            .enumerate()
            .map(|(class_id, value)| {
                (
                    class_id,
                    if denominator == 0.0 {
                        0.0
                    } else {
                        (value - maximum).exp() / denominator
                    },
                )
            })
            .max_by(|(_, left), (_, right)| left.total_cmp(right))
            .ok_or_else(|| "layout query has no class scores".to_owned())?;
        if score < threshold {
            continue;
        }
        let box_start = query * 4;
        let [center_x, center_y, width, height] = output.boxes[box_start..box_start + 4]
            .try_into()
            .map_err(|_| "layout box does not contain four values".to_owned())?;
        let half_width = width.abs() * image_width as f32 / 2.0;
        let half_height = height.abs() * image_height as f32 / 2.0;
        let x0 = (center_x * image_width as f32 - half_width).clamp(0.0, image_width as f32);
        let y0 = (center_y * image_height as f32 - half_height).clamp(0.0, image_height as f32);
        let x1 = (center_x * image_width as f32 + half_width).clamp(0.0, image_width as f32);
        let y1 = (center_y * image_height as f32 + half_height).clamp(0.0, image_height as f32);
        retained.push(RetainedRegion {
            query,
            order_score: 0.0,
            region: LayoutRegion {
                class_id,
                label: layout_label(class_id)
                    .ok_or_else(|| format!("unknown layout class {class_id}"))?
                    .to_owned(),
                confidence: score,
                box_points: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]],
                order: 0,
                text: None,
            },
        });
    }

    let retained_queries = retained.iter().map(|item| item.query).collect::<Vec<_>>();
    for (retained_index, item) in retained.iter_mut().enumerate() {
        let query = item.query;
        let mut vote = 0.0;
        for (other_index, other_query) in retained_queries.iter().copied().enumerate() {
            if other_index == retained_index {
                continue;
            }
            let logit = output.order_logits[query * queries + other_query];
            let probability = sigmoid(logit);
            vote += if other_index > retained_index {
                probability
            } else {
                1.0 - probability
            };
        }
        item.order_score = vote;
    }

    // PP-DocLayoutV3's reference decoder uses pairwise order votes and then
    // refines the result by the document's spatial reading direction.
    retained.sort_by(|left, right| {
        let left_y = center(left.region.box_points, 1);
        let right_y = center(right.region.box_points, 1);
        let left_x = center(left.region.box_points, 0);
        let right_x = center(right.region.box_points, 0);
        quantized_coordinate(left_y)
            .cmp(&quantized_coordinate(right_y))
            .then(quantized_coordinate(left_x).cmp(&quantized_coordinate(right_x)))
            .then(right.order_score.total_cmp(&left.order_score))
            .then(left.query.cmp(&right.query))
    });
    for (order, item) in retained.iter_mut().enumerate() {
        item.region.order = order;
    }
    Ok(retained.into_iter().map(|item| item.region).collect())
}

/// Hàm `associate_ocr_regions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `associate_ocr_regions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn associate_ocr_regions(
    layout_regions: &mut [LayoutRegion],
    ocr_regions: &[crate::pipeline::TextRegion],
) {
    for ocr_region in ocr_regions {
        let ocr_bounds = bounds(ocr_region.box_points);
        let ocr_area = area(ocr_bounds);
        if ocr_area == 0.0 {
            continue;
        }
        let best = layout_regions
            .iter()
            .enumerate()
            .filter_map(|(index, layout_region)| {
                let layout_bounds = bounds(layout_region.box_points);
                let overlap = intersection_area(ocr_bounds, layout_bounds);
                if overlap == 0.0 {
                    return None;
                }
                let contained = overlap >= ocr_area * 0.999;
                Some((
                    index,
                    if contained {
                        1.0 + overlap / ocr_area
                    } else {
                        overlap / ocr_area
                    },
                ))
            })
            .max_by(|(_, left), (_, right)| left.total_cmp(right));
        if let Some((index, _)) = best {
            let text = &mut layout_regions[index].text;
            match text {
                Some(existing) => {
                    existing.push('\n');
                    existing.push_str(&ocr_region.text);
                }
                None => *text = Some(ocr_region.text.clone()),
            }
        }
    }
}

// Hàm `sigmoid` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `sigmoid` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn sigmoid(value: f32) -> f32 {
    if value >= 0.0 {
        1.0 / (1.0 + (-value).exp())
    } else {
        let exponential = value.exp();
        exponential / (1.0 + exponential)
    }
}

// Kiểu `RetainedRegion` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `RetainedRegion` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct RetainedRegion {
    query: usize,
    order_score: f32,
    region: LayoutRegion,
}

// Hàm `center` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `center` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn center(points: [[f32; 2]; 4], axis: usize) -> f32 {
    points.iter().map(|point| point[axis]).sum::<f32>() / 4.0
}

// Hàm `quantized_coordinate` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `quantized_coordinate` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn quantized_coordinate(value: f32) -> i32 {
    (value / 10.0).round() as i32
}

// Alias `Bounds` đặt tên miền cho một kiểu kỹ thuật để các hàm trong module dễ đọc và nhất quán hơn.
// Usage: dùng `Bounds` thay cho kiểu nền trong chữ ký hàm và các cấu trúc dữ liệu liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
type Bounds = (f32, f32, f32, f32);

// Hàm `bounds` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `bounds` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn bounds(points: [[f32; 2]; 4]) -> Bounds {
    points.iter().fold(
        (
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ),
        |(min_x, min_y, max_x, max_y), [x, y]| {
            (min_x.min(*x), min_y.min(*y), max_x.max(*x), max_y.max(*y))
        },
    )
}

// Hàm `area` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `area` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn area((min_x, min_y, max_x, max_y): Bounds) -> f32 {
    (max_x - min_x).max(0.0) * (max_y - min_y).max(0.0)
}

// Hàm `intersection_area` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `intersection_area` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn intersection_area(left: Bounds, right: Bounds) -> f32 {
    let min_x = left.0.max(right.0);
    let min_y = left.1.max(right.1);
    let max_x = left.2.min(right.2);
    let max_y = left.3.min(right.3);
    area((min_x, min_y, max_x, max_y))
}
