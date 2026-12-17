pub use components::{
    BlockMark, HEADING_SIZE_RATIO, InlineMark, ListKind, RteCommand as NoteCommand, RteDecorations as NoteDecorations,
    StickyStyle, char_len as note_char_len, clamp_chars, insert_chars,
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
    fn default_heading_is_h1() {
        assert_eq!(NoteCommand::default_heading(), NoteCommand::Heading(1));
    }

    #[test]
    fn clamp_refuses_chars_past_1000() {
        let full: String = "a".repeat(NOTE_MAX_CHARS);
        assert_eq!(note_char_len(&full), 1000);
        assert_eq!(insert_note(&full, full.len(), "x"), None);
        assert_eq!(clamp_note(&(full.clone() + "zzz")).chars().count(), 1000);
    }
}
