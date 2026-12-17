/// Design §4.1: maximum note length in Unicode scalar values.
pub const NOTE_MAX_CHARS: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteCommand {
    Bold,
    Italic,
    Heading(u8),
    Quote,
    BulletList,
    OrderedList,
    Link,
    Strikethrough,
    Todo,
    IndentList,
    HorizontalRule,
    ClearFormatting,
}

impl NoteCommand {
    pub fn default_heading() -> Self {
        Self::Heading(1)
    }
}

/// Keep at most [`NOTE_MAX_CHARS`] characters. Extra input is dropped, not stored.
pub fn clamp_note(text: &str) -> String {
    text.chars().take(NOTE_MAX_CHARS).collect()
}

pub fn note_char_len(text: &str) -> usize {
    text.chars().count()
}

/// Insert `chunk` at `at` (byte index, clamped). Returns `None` when the note is
/// already full and `chunk` is non-empty.
pub fn insert_note(note: &str, at: usize, chunk: &str) -> Option<String> {
    if chunk.is_empty() {
        return Some(note.to_string());
    }
    let used = note_char_len(note);
    if used >= NOTE_MAX_CHARS {
        return None;
    }
    let remaining = NOTE_MAX_CHARS - used;
    let insert: String = chunk.chars().take(remaining).collect();
    if insert.is_empty() {
        return None;
    }
    let at = at.min(note.len());
    let at = floor_char_boundary(note, at);
    let mut out = String::with_capacity(note.len() + insert.len());
    out.push_str(&note[..at]);
    out.push_str(&insert);
    out.push_str(&note[at..]);
    Some(out)
}

pub fn replace_note(text: &str) -> String {
    clamp_note(text)
}

fn floor_char_boundary(s: &str, mut i: usize) -> usize {
    if i >= s.len() {
        return s.len();
    }
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Apply a formatting command to `note`. Empty selection uses the whole buffer,
/// or inserts at the end when the buffer is empty.
pub fn apply_command(note: &str, command: NoteCommand) -> String {
    let selection = if note.is_empty() {
        0..0
    } else {
        0..note.len()
    };
    let result = apply_command_on_range(note, selection, command);
    if note_char_len(&result) <= NOTE_MAX_CHARS { result } else { note.to_owned() }
}

pub fn apply_command_on_range(
    note: &str,
    range: std::ops::Range<usize>,
    command: NoteCommand,
) -> String {
    let start = floor_char_boundary(note, range.start.min(note.len()));
    let end = floor_char_boundary(note, range.end.min(note.len()));
    let (before, selected, after) = (&note[..start], &note[start..end], &note[end..]);
    let replacement = match command {
        NoteCommand::Bold => wrap_inline(selected, "**", "**"),
        NoteCommand::Italic => wrap_inline(selected, "*", "*"),
        NoteCommand::Strikethrough => wrap_inline(selected, "~~", "~~"),
        NoteCommand::Link => wrap_link(selected),
        NoteCommand::Heading(level) => prefix_block(selected, &heading_marker(level)),
        NoteCommand::Quote => prefix_block(selected, "> "),
        NoteCommand::BulletList => prefix_block(selected, "- "),
        NoteCommand::OrderedList => prefix_block(selected, "1. "),
        NoteCommand::Todo => prefix_todo(selected),
        NoteCommand::IndentList => indent_list(selected),
        NoteCommand::HorizontalRule => insert_rule(before, selected, after),
        NoteCommand::ClearFormatting => clear_formatting(selected),
    };
    let mut out = String::new();
    out.push_str(before);
    out.push_str(&replacement);
    out.push_str(after);
    out
}

fn heading_marker(level: u8) -> String {
    let n = level.clamp(1, 6) as usize;
    format!("{} ", "#".repeat(n))
}

fn wrap_inline(selected: &str, open: &str, close: &str) -> String {
    let inner = if selected.is_empty() { "văn bản" } else { selected };
    format!("{open}{inner}{close}")
}

fn wrap_link(selected: &str) -> String {
    let label = if selected.is_empty() { "nhãn" } else { selected };
    format!("[{label}](URL)")
}

fn prefix_block(selected: &str, marker: &str) -> String {
    if selected.is_empty() {
        return format!("{marker}mục");
    }
    transform_lines(selected, |line| format!("{marker}{}", strip_heading_and_quote(line)))
}

fn transform_lines(text: &str, mut transform: impl FnMut(&str) -> String) -> String {
    let mut result = String::new();
    for line in text.split_inclusive('\n') {
        let (body, newline) = if let Some(body) = line.strip_suffix("\r\n") {
            (body, "\r\n")
        } else {
            line.strip_suffix('\n').map_or((line, ""), |body| (body, "\n"))
        };
        result.push_str(&transform(body));
        result.push_str(newline);
    }
    result
}

fn strip_heading_and_quote(line: &str) -> &str {
    let mut s = line.trim_start();
    if let Some(rest) = s.strip_prefix("> ") {
        s = rest;
    }
    let hashes = s.chars().take_while(|c| *c == '#').count();
    if hashes > 0 && hashes <= 6 {
        let rest = &s[hashes..];
        s = rest.strip_prefix(' ').unwrap_or(rest);
    }
    s
}

fn prefix_todo(selected: &str) -> String {
    if selected.is_empty() {
        return "- [ ] mục".into();
    }
    transform_lines(selected, |line| {
            let t = line.trim_start();
            if t.starts_with("- [ ]") {
                t.replacen("- [ ]", "- [x]", 1)
            } else if t.starts_with("- [x]") {
                t.replacen("- [x]", "- [ ]", 1)
            } else {
                format!("- [ ] {t}")
            }
        })
}

fn indent_list(selected: &str) -> String {
    if selected.is_empty() {
        return "  - mục".into();
    }
    transform_lines(selected, |line| {
            if line.trim_start().starts_with("- ") || looks_ordered(line.trim_start()) {
                format!("  {line}")
            } else {
                format!("  - {line}")
            }
        })
}

fn looks_ordered(line: &str) -> bool {
    let mut chars = line.chars();
    matches!(chars.next(), Some('0'..='9')) && line.contains(". ")
}

fn insert_rule(before: &str, selected: &str, after: &str) -> String {
    let mut result = selected.to_string();
    if !before.is_empty() || !selected.is_empty() {
        if !selected.ends_with('\n') && !(selected.is_empty() && before.ends_with('\n')) {
            result.push('\n');
        }
    }
    result.push_str("---");
    if !after.is_empty() && !after.starts_with('\n') && !after.starts_with("\r\n") {
        result.push('\n');
    }
    result
}

fn clear_formatting(selected: &str) -> String {
    transform_lines(selected, strip_line_markup)
        .replace("**", "")
        .replace("~~", "")
        .replace('*', "")
}

fn strip_line_markup(line: &str) -> String {
    let mut s = line.trim_start();
    while s.starts_with("  ") {
        s = &s[2..];
    }
    if s == "---" {
        return String::new();
    }
    if let Some(rest) = s.strip_prefix("> ") {
        s = rest;
    }
    let hashes = s.chars().take_while(|c| *c == '#').count();
    if hashes > 0 && hashes <= 6 {
        let rest = &s[hashes..];
        s = rest.strip_prefix(' ').unwrap_or(rest);
    }
    if let Some(rest) = s.strip_prefix("- [ ] ") {
        s = rest;
    } else if let Some(rest) = s.strip_prefix("- [x] ") {
        s = rest;
    } else if let Some(rest) = s.strip_prefix("- ") {
        s = rest;
    } else if looks_ordered(s) {
        if let Some((_, rest)) = s.split_once(". ") {
            s = rest;
        }
    }
    if let Some(inner) = parse_md_link(s) {
        return inner;
    }
    s.to_string()
}

fn parse_md_link(s: &str) -> Option<String> {
    let rest = s.strip_prefix('[')?;
    let (label, rest) = rest.split_once("](")?;
    rest.strip_suffix(')')?;
    Some(label.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_commands_preserve_selected_newline() {
        for (command, expected) in [
            (NoteCommand::Heading(1), "# abc\ndef"),
            (NoteCommand::Quote, "> abc\ndef"),
            (NoteCommand::BulletList, "- abc\ndef"),
            (NoteCommand::OrderedList, "1. abc\ndef"),
            (NoteCommand::Todo, "- [ ] abc\ndef"),
            (NoteCommand::IndentList, "  - abc\ndef"),
            (NoteCommand::ClearFormatting, "abc\ndef"),
        ] {
            assert_eq!(apply_command_on_range("abc\ndef", 0..4, command), expected, "{command:?}");
        }
    }

    #[test]
    fn crlf_block_formatting_preserves_line_endings() {
        assert_eq!(apply_command("---\r\n[label](URL)\r\n", NoteCommand::ClearFormatting), "\r\nlabel\r\n");
        assert_eq!(apply_command("abc\r\ndef\r\n", NoteCommand::Heading(1)), "# abc\r\n# def\r\n");
    }

    #[test]
    fn horizontal_rule_is_separate_from_suffix() {
        for (text, range, expected) in [
            ("abc\ndef", 0..4, "abc\n---\ndef"),
            ("abcdef", 0..3, "abc\n---\ndef"),
            ("abc", 0..3, "abc\n---"),
            ("abc\n", 0..4, "abc\n---"),
        ] {
            assert_eq!(apply_command_on_range(text, range, NoteCommand::HorizontalRule), expected);
        }
    }

    #[test]
    fn default_heading_is_h1() {
        assert_eq!(NoteCommand::default_heading(), NoteCommand::Heading(1));
        assert_eq!(apply_command("hello", NoteCommand::Heading(1)), "# hello");
    }

    #[test]
    fn clamp_refuses_chars_past_1000() {
        let full: String = "a".repeat(NOTE_MAX_CHARS);
        assert_eq!(note_char_len(&full), 1000);
        assert_eq!(insert_note(&full, full.len(), "x"), None);
        assert_eq!(clamp_note(&(full.clone() + "zzz")).len(), 1000);
    }

    #[test]
    fn insert_accepts_up_to_remaining() {
        let note: String = "b".repeat(998);
        let out = insert_note(&note, note.len(), "xyz").unwrap();
        assert_eq!(note_char_len(&out), 1000);
        assert!(out.ends_with("xy"));
        assert!(!out.ends_with("xyz"));
    }

    #[test]
    fn wrap_commands_use_design_markdown() {
        assert_eq!(apply_command("x", NoteCommand::Bold), "**x**");
        assert_eq!(apply_command("x", NoteCommand::Italic), "*x*");
        assert_eq!(apply_command("x", NoteCommand::Strikethrough), "~~x~~");
        assert_eq!(apply_command("x", NoteCommand::Link), "[x](URL)");
        assert_eq!(apply_command("x", NoteCommand::Quote), "> x");
        assert_eq!(apply_command("x", NoteCommand::BulletList), "- x");
        assert_eq!(apply_command("x", NoteCommand::OrderedList), "1. x");
        assert_eq!(apply_command("", NoteCommand::HorizontalRule), "---");
        assert_eq!(apply_command("x", NoteCommand::Todo), "- [ ] x");
        assert_eq!(apply_command("- [ ] x", NoteCommand::Todo), "- [x] x");
        assert_eq!(apply_command("- x", NoteCommand::IndentList), "  - x");
        assert_eq!(
            apply_command("**x**", NoteCommand::ClearFormatting),
            "x"
        );
        assert_eq!(apply_command("x", NoteCommand::Heading(6)), "###### x");
    }

    #[test]
    fn oversized_formatting_preserves_original() {
        let body = "n".repeat(998);
        assert_eq!(apply_command(&body, NoteCommand::Bold), body);
        let fits = "n".repeat(996);
        assert_eq!(note_char_len(&apply_command(&fits, NoteCommand::Bold)), 1000);
    }
}
