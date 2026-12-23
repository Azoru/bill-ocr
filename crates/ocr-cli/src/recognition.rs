//! Tiền xử lý crop, giải mã CTC và đọc dictionary cho text recognizer. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use image::{RgbImage, imageops::FilterType};
use ndarray::Array4;

/// Kiểu `DecodedText` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `DecodedText` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedText {
    pub text: String,
    pub confidence: f32,
}

/// Hàm `preprocess_recognition` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `preprocess_recognition` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn preprocess_recognition(crop: &RgbImage) -> Result<Array4<f32>, String> {
    if crop.width() == 0 || crop.height() == 0 {
        return Err("recognition crop is empty".into());
    }
    let target_width =
        ((crop.width() as f32 * 48.0 / crop.height() as f32).ceil() as u32).clamp(1, 320);
    let resized = image::imageops::resize(crop, target_width, 48, FilterType::Lanczos3);
    let mut tensor = Array4::from_elem((1, 3, 48, 320), 0.0);
    for y in 0..48 {
        for x in 0..target_width {
            let pixel = resized.get_pixel(x, y).0;
            for channel in 0..3 {
                tensor[[0, channel, y as usize, x as usize]] =
                    f32::from(pixel[channel]) / 127.5 - 1.0;
            }
        }
    }
    Ok(tensor)
}

/// Hàm `decode_ctc` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `decode_ctc` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn decode_ctc(logits: &[Vec<f32>], dictionary: &[&str]) -> Result<DecodedText, String> {
    if dictionary.is_empty() || logits.is_empty() {
        return Err("recognition output or dictionary is empty".into());
    }
    let blank = if dictionary.first() == Some(&"") {
        0
    } else {
        return Err("dictionary must include a CTC blank token".into());
    };
    let expected_classes = dictionary.len();
    let mut text = String::new();
    let mut confidence_sum = 0.0;
    let mut confidence_count = 0usize;
    let mut previous = None;
    for timestep in logits {
        if timestep.len() != expected_classes {
            return Err(format!(
                "recognition output width {} does not match dictionary size {}",
                timestep.len(),
                expected_classes
            ));
        }
        let index = timestep
            .iter()
            .copied()
            .enumerate()
            .max_by(|(_, left), (_, right)| left.total_cmp(right))
            .map(|(index, _)| index)
            .ok_or_else(|| "recognition timestep is empty".to_owned())?;
        if index != blank && Some(index) != previous {
            text.push_str(dictionary[index]);
            confidence_sum += softmax_probability(timestep, index);
            confidence_count += 1;
        }
        previous = Some(index);
    }
    Ok(DecodedText {
        text,
        confidence: if confidence_count == 0 {
            0.0
        } else {
            confidence_sum / confidence_count as f32
        },
    })
}

// Hàm `softmax_probability` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `softmax_probability` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn softmax_probability(scores: &[f32], selected: usize) -> f32 {
    let maximum = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let denominator = scores
        .iter()
        .map(|score| (*score - maximum).exp())
        .sum::<f32>();
    if denominator == 0.0 {
        0.0
    } else {
        (scores[selected] - maximum).exp() / denominator
    }
}

/// Hàm `read_dictionary` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `read_dictionary` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn read_dictionary(path: &std::path::Path) -> Result<Vec<String>, std::io::Error> {
    std::fs::read_to_string(path).map(|text| {
        text.lines()
            .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
            .collect()
    })
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::read_dictionary;

    // Hàm `dictionary_reader_removes_crlf_line_endings_without_losing_unicode` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `dictionary_reader_removes_crlf_line_endings_without_losing_unicode` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn dictionary_reader_removes_crlf_line_endings_without_losing_unicode() {
        let path = std::env::temp_dir().join(format!(
            "ocr-cli-dictionary-{}-{}.txt",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));
        fs::write(&path, "a\r\nễ\r\n").expect("write dictionary fixture");

        let dictionary = read_dictionary(&path).expect("read dictionary fixture");

        fs::remove_file(path).expect("remove dictionary fixture");
        assert_eq!(dictionary, ["a", "ễ"]);
    }
}
