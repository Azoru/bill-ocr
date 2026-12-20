pub use components::{
    BlockMark, ListKind, RteCommand as NoteCommand, RteDecorations as NoteDecorations, StickyStyle,
    char_len as note_char_len, clamp_chars, insert_chars,
};

/// Design §4.1: maximum note length in Unicode scalar values.
pub const NOTE_MAX_CHARS: usize = 1000;

pub fn clamp_note(text: &str) -> String {
    clamp_chars(text, Some(NOTE_MAX_CHARS))
}

pub fn replace_note(text: &str) -> String {
    clamp_note(text)
}

pub fn insert_note(note: &str, at: usize, chunk: &str) -> Option<String> {
    insert_chars(note, at, chunk, Some(NOTE_MAX_CHARS))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_refuses_chars_past_1000() {
        let full: String = "a".repeat(NOTE_MAX_CHARS);
        assert_eq!(note_char_len(&full), 1000);
        assert_eq!(insert_note(&full, full.len(), "x"), None);
        assert_eq!(clamp_note(&(full.clone() + "zzz")).chars().count(), 1000);
    }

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
