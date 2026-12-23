//! Các phép biến đổi note, giới hạn ký tự Unicode và lệnh formatting liên quan. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
pub use components::{
    BlockMark, ListKind, RteCommand as NoteCommand, RteDecorations as NoteDecorations, StickyStyle,
    char_len as note_char_len, clamp_chars, insert_chars,
};

/// Design §4.1: maximum note length in Unicode scalar values.
pub const NOTE_MAX_CHARS: usize = 1000;

/// Hàm `clamp_note` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `clamp_note` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn clamp_note(text: &str) -> String {
    clamp_chars(text, Some(NOTE_MAX_CHARS))
}

/// Hàm `replace_note` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `replace_note` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn replace_note(text: &str) -> String {
    clamp_note(text)
}

/// Hàm `insert_note` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `insert_note` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn insert_note(note: &str, at: usize, chunk: &str) -> Option<String> {
    insert_chars(note, at, chunk, Some(NOTE_MAX_CHARS))
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::*;

    // Hàm `clamp_refuses_chars_past_1000` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `clamp_refuses_chars_past_1000` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn clamp_refuses_chars_past_1000() {
        let full: String = "a".repeat(NOTE_MAX_CHARS);
        assert_eq!(note_char_len(&full), 1000);
        assert_eq!(insert_note(&full, full.len(), "x"), None);
        assert_eq!(clamp_note(&(full.clone() + "zzz")).chars().count(), 1000);
    }

    // Hàm `note_cap_counts_vietnamese_scalars_not_bytes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `note_cap_counts_vietnamese_scalars_not_bytes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn note_cap_counts_vietnamese_scalars_not_bytes() {
        let full: String = "ễ".repeat(NOTE_MAX_CHARS);
        assert_eq!(full.len(), NOTE_MAX_CHARS * 3);
        assert_eq!(note_char_len(&full), 1000);
        assert_eq!(insert_note(&full, full.len(), "ế"), None);
        assert_eq!(clamp_note(&(full.clone() + "ễ")).chars().count(), 1000);
        let two = "ễễ";
        let out = insert_note(two, 3, "a").unwrap();
        assert_eq!(out, "ễaễ");
        let mid = insert_note(two, 1, "!").unwrap();
        assert_eq!(mid, "!ễễ");
    }
}
