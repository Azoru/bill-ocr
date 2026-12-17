/// Design §4.1: maximum note length in Unicode scalar values.
pub const NOTE_MAX_CHARS: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteCommand {
    Bold,
    Italic,
    Heading(u8),
    BulletList,
    OrderedList,
    Link,
    Strikethrough,
    IndentList,
    ClearFormatting,
}

impl NoteCommand {
    pub fn default_heading() -> Self {
        Self::Heading(1)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListKind {
    #[default]
    None,
    Bullet,
    Numbered,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StickyStyle {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InlineMark {
    pub range: std::ops::Range<usize>,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub link: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockMark {
    pub range: std::ops::Range<usize>,
    pub heading: Option<u8>,
    pub list: ListKind,
    pub indent: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NoteDecorations {
    pub inline: Vec<InlineMark>,
    pub blocks: Vec<BlockMark>,
}

/// Markdown TextView heading sizes vs body (§4.1). HighlightStyle has no font_size;
/// callers apply these as Editor `text_size` refinements per line when an API exists.
pub const HEADING_SIZE_RATIO: [f32; 6] = [1.8, 4.0 / 3.0, 17.0 / 15.0, 1.0, 14.0 / 15.0, 13.0 / 15.0];

pub fn clamp_note(text: &str) -> String {
    text.chars().take(NOTE_MAX_CHARS).collect()
}

pub fn note_char_len(text: &str) -> usize {
    text.chars().count()
}

pub fn replace_note(text: &str) -> String {
    clamp_note(text)
}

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
    let at = floor_char_boundary(note, at.min(note.len()));
    let mut out = String::with_capacity(note.len() + insert.len());
    out.push_str(&note[..at]);
    out.push_str(&insert);
    out.push_str(&note[at..]);
    Some(out)
}

pub fn floor_char_boundary(s: &str, mut i: usize) -> usize {
    if i >= s.len() {
        return s.len();
    }
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

pub fn line_bounds(text: &str, offset: usize) -> std::ops::Range<usize> {
    let offset = offset.min(text.len());
    let start = text[..offset].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = text[offset..]
        .find('\n')
        .map(|i| offset + i)
        .unwrap_or(text.len());
    start..end
}

pub fn lines_touched(text: &str, range: std::ops::Range<usize>) -> Vec<std::ops::Range<usize>> {
    let start = floor_char_boundary(text, range.start.min(text.len()));
    let end = floor_char_boundary(text, range.end.min(text.len()));
    let first = line_bounds(text, start).start;
    let last = if end > start {
        line_bounds(text, end.saturating_sub(1)).end
    } else {
        line_bounds(text, start).end
    };
    let slice = &text[first..last.min(text.len())];
    let mut out = Vec::new();
    let mut acc = first;
    for line in slice.split('\n') {
        out.push(acc..acc + line.len());
        acc += line.len() + 1;
    }
    if out.is_empty() {
        out.push(first..last);
    }
    out
}

fn adjust_range(
    range: std::ops::Range<usize>,
    edit: std::ops::Range<usize>,
    new_len: usize,
) -> Option<std::ops::Range<usize>> {
    let inserted_end = edit.start + new_len;
    if range.end <= edit.start {
        return Some(range);
    }
    if range.start >= edit.end {
        let delta = new_len as isize - edit.len() as isize;
        return Some(
            range.start.saturating_add_signed(delta)..range.end.saturating_add_signed(delta),
        );
    }
    if range.start >= edit.start && range.end <= edit.end {
        return None;
    }
    let start = if range.start < edit.start {
        range.start
    } else {
        inserted_end
    };
    let end = if range.end > edit.end {
        range.end - edit.len() + new_len
    } else {
        inserted_end
    };
    if start >= end {
        None
    } else {
        Some(start..end)
    }
}

impl NoteDecorations {
    pub fn adjust_edit(&mut self, edit: std::ops::Range<usize>, new_len: usize) {
        self.inline = self
            .inline
            .drain(..)
            .filter_map(|mut mark| {
                mark.range = adjust_range(mark.range, edit.clone(), new_len)?;
                Some(mark)
            })
            .collect();
        self.blocks = self
            .blocks
            .drain(..)
            .filter_map(|mut mark| {
                mark.range = adjust_range(mark.range, edit.clone(), new_len)?;
                Some(mark)
            })
            .collect();
    }

    pub fn apply_sticky(&mut self, range: std::ops::Range<usize>, sticky: StickyStyle) {
        if range.is_empty() || !(sticky.bold || sticky.italic || sticky.strike) {
            return;
        }
        self.inline.push(InlineMark {
            range,
            bold: sticky.bold,
            italic: sticky.italic,
            strike: sticky.strike,
            link: false,
        });
    }

    fn block_for_line(&mut self, line: std::ops::Range<usize>) -> &mut BlockMark {
        if let Some(i) = self.blocks.iter().position(|b| b.range == line) {
            return &mut self.blocks[i];
        }
        self.blocks.push(BlockMark {
            range: line,
            ..Default::default()
        });
        self.blocks.last_mut().unwrap()
    }

    pub fn toggle_inline(&mut self, range: std::ops::Range<usize>, command: NoteCommand) {
        if range.is_empty() {
            return;
        }
        let all_on = self.inline.iter().any(|m| {
            m.range.start <= range.start
                && m.range.end >= range.end
                && match command {
                    NoteCommand::Bold => m.bold,
                    NoteCommand::Italic => m.italic,
                    NoteCommand::Strikethrough => m.strike,
                    NoteCommand::Link => m.link,
                    _ => false,
                }
        });
        match command {
            NoteCommand::Bold | NoteCommand::Italic | NoteCommand::Strikethrough | NoteCommand::Link => {
                if all_on {
                    for mark in &mut self.inline {
                        if ranges_overlap(&mark.range, &range) {
                            match command {
                                NoteCommand::Bold => mark.bold = false,
                                NoteCommand::Italic => mark.italic = false,
                                NoteCommand::Strikethrough => mark.strike = false,
                                NoteCommand::Link => mark.link = false,
                                _ => {}
                            }
                        }
                    }
                    self.inline
                        .retain(|m| m.bold || m.italic || m.strike || m.link);
                } else {
                    self.inline.push(InlineMark {
                        range,
                        bold: matches!(command, NoteCommand::Bold),
                        italic: matches!(command, NoteCommand::Italic),
                        strike: matches!(command, NoteCommand::Strikethrough),
                        link: matches!(command, NoteCommand::Link),
                    });
                }
            }
            _ => {}
        }
    }

    pub fn toggle_heading(&mut self, text: &str, selection: std::ops::Range<usize>, level: u8) {
        let level = level.clamp(1, 6);
        for line in lines_touched(text, selection) {
            let block = self.block_for_line(line);
            block.heading = if block.heading == Some(level) {
                None
            } else {
                Some(level)
            };
        }
    }

    pub fn toggle_list(&mut self, text: &str, selection: std::ops::Range<usize>, kind: ListKind) {
        for line in lines_touched(text, selection) {
            let block = self.block_for_line(line);
            block.list = if block.list == kind {
                ListKind::None
            } else {
                kind
            };
        }
        self.prune_empty_blocks();
    }

    pub fn toggle_indent(&mut self, text: &str, selection: std::ops::Range<usize>) {
        for line in lines_touched(text, selection) {
            let block = self.block_for_line(line);
            block.indent = !block.indent;
        }
        self.prune_empty_blocks();
    }

    pub fn clear_range(&mut self, range: std::ops::Range<usize>) {
        if range.is_empty() {
            self.inline.clear();
            self.blocks.clear();
            return;
        }
        self.inline.retain(|m| !ranges_overlap(&m.range, &range));
        self.blocks.retain(|m| !ranges_overlap(&m.range, &range));
    }

    fn prune_empty_blocks(&mut self) {
        self.blocks
            .retain(|b| b.heading.is_some() || b.list != ListKind::None || b.indent);
    }

    /// Numbered prefix labels for consecutive numbered-list line blocks.
    pub fn numbered_labels(&self, text: &str) -> Vec<(std::ops::Range<usize>, String)> {
        let mut lines: Vec<_> = self
            .blocks
            .iter()
            .filter(|b| b.list == ListKind::Numbered)
            .map(|b| b.range.clone())
            .collect();
        lines.sort_by_key(|r| r.start);
        let mut out = Vec::new();
        let mut n = 0u32;
        let mut prev_end: Option<usize> = None;
        for range in lines {
            let consecutive = prev_end.is_some_and(|end| {
                text.get(end..range.start)
                    .is_some_and(|gap| gap == "\n" || gap.is_empty())
            });
            if consecutive {
                n += 1;
            } else {
                n = 1;
            }
            prev_end = Some(range.end);
            out.push((range, format!("{n}.")));
        }
        out
    }

    pub fn first_list_kind(&self) -> ListKind {
        self.blocks
            .first()
            .map(|b| b.list)
            .unwrap_or(ListKind::None)
    }

    pub fn bullet_ranges(&self) -> Vec<std::ops::Range<usize>> {
        self.blocks
            .iter()
            .filter(|b| b.list == ListKind::Bullet)
            .map(|b| b.range.clone())
            .collect()
    }
}

fn ranges_overlap(a: &std::ops::Range<usize>, b: &std::ops::Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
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

    #[test]
    fn insert_accepts_up_to_remaining() {
        let note: String = "b".repeat(998);
        let out = insert_note(&note, note.len(), "xyz").unwrap();
        assert_eq!(note_char_len(&out), 1000);
        assert!(out.ends_with("xy"));
        assert!(!out.ends_with("xyz"));
    }

    #[test]
    fn prefix_decorations_do_not_add_characters() {
        let text = "ab";
        let mut d = NoteDecorations::default();
        d.toggle_list(text, 0..2, ListKind::Bullet);
        assert_eq!(note_char_len(text), 2);
        assert_eq!(d.bullet_ranges(), vec![0..2]);
    }

    #[test]
    fn numbered_labels_restart_after_gap() {
        let text = "a\nb\nc";
        let mut d = NoteDecorations::default();
        d.toggle_list(text, 0..1, ListKind::Numbered);
        d.toggle_list(text, 4..5, ListKind::Numbered);
        let labels = d.numbered_labels(text);
        assert_eq!(labels[0].1, "1.");
        assert_eq!(labels[1].1, "1.");
        d.toggle_list(text, 2..3, ListKind::Numbered);
        let labels = d.numbered_labels(text);
        assert_eq!(
            labels.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>(),
            ["1.", "2.", "3."]
        );
    }

    #[test]
    fn heading_switch_replaces_level() {
        let text = "title";
        let mut d = NoteDecorations::default();
        d.toggle_heading(text, 0..5, 1);
        assert_eq!(d.blocks[0].heading, Some(1));
        d.toggle_heading(text, 0..5, 2);
        assert_eq!(d.blocks[0].heading, Some(2));
        d.toggle_heading(text, 0..5, 2);
        assert_eq!(d.blocks[0].heading, None);
    }

    #[test]
    fn inline_toggle_and_clear() {
        let mut d = NoteDecorations::default();
        d.toggle_inline(0..4, NoteCommand::Bold);
        assert!(d.inline[0].bold);
        d.toggle_inline(0..4, NoteCommand::Bold);
        assert!(d.inline.is_empty());
        d.toggle_inline(0..4, NoteCommand::Italic);
        d.toggle_inline(0..4, NoteCommand::Link);
        d.clear_range(0..4);
        assert!(d.inline.is_empty());
    }

    #[test]
    fn link_empty_selection_is_noop() {
        let mut d = NoteDecorations::default();
        d.toggle_inline(3..3, NoteCommand::Link);
        assert!(d.inline.is_empty());
    }

    #[test]
    fn sticky_applies_to_inserted_range() {
        let mut d = NoteDecorations::default();
        d.apply_sticky(
            0..3,
            StickyStyle {
                bold: true,
                italic: false,
                strike: true,
            },
        );
        assert_eq!(d.inline[0].range, 0..3);
        assert!(d.inline[0].bold && d.inline[0].strike);
    }

    #[test]
    fn indent_toggles_without_tab_characters() {
        let text = "item";
        let mut d = NoteDecorations::default();
        d.toggle_indent(text, 0..4);
        assert!(d.blocks[0].indent);
        assert_eq!(text, "item");
    }

    #[test]
    fn heading_size_ratios_match_markdown_textview() {
        assert!((HEADING_SIZE_RATIO[0] - 1.8).abs() < f32::EPSILON);
        assert!((HEADING_SIZE_RATIO[1] - 4.0 / 3.0).abs() < f32::EPSILON);
        assert!((HEADING_SIZE_RATIO[2] - 17.0 / 15.0).abs() < f32::EPSILON);
        assert!((HEADING_SIZE_RATIO[3] - 1.0).abs() < f32::EPSILON);
        assert!((HEADING_SIZE_RATIO[4] - 14.0 / 15.0).abs() < f32::EPSILON);
        assert!((HEADING_SIZE_RATIO[5] - 13.0 / 15.0).abs() < f32::EPSILON);
    }
}
