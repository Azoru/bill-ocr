/// Optional Unicode-scalar cap. `None` means unlimited (RTE default).
pub fn clamp_chars(text: &str, max: Option<usize>) -> String {
    match max {
        Some(n) => text.chars().take(n).collect(),
        None => text.to_string(),
    }
}

pub fn char_len(text: &str) -> usize {
    text.chars().count()
}

pub fn insert_chars(text: &str, at: usize, chunk: &str, max: Option<usize>) -> Option<String> {
    if chunk.is_empty() {
        return Some(text.to_string());
    }
    let used = char_len(text);
    if let Some(max) = max {
        if used >= max {
            return None;
        }
        let remaining = max - used;
        let insert: String = chunk.chars().take(remaining).collect();
        if insert.is_empty() {
            return None;
        }
        let at = floor_char_boundary(text, at.min(text.len()));
        let mut out = String::with_capacity(text.len() + insert.len());
        out.push_str(&text[..at]);
        out.push_str(&insert);
        out.push_str(&text[at..]);
        return Some(out);
    }
    let at = floor_char_boundary(text, at.min(text.len()));
    let mut out = String::with_capacity(text.len() + chunk.len());
    out.push_str(&text[..at]);
    out.push_str(chunk);
    out.push_str(&text[at..]);
    Some(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RteCommand {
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

impl RteCommand {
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
pub struct RteDecorations {
    pub inline: Vec<InlineMark>,
    pub blocks: Vec<BlockMark>,
}

/// Markdown TextView heading sizes vs body (§4.1). HighlightStyle has no font_size;
/// callers apply these as Editor `text_size` refinements per line when an API exists.
pub const HEADING_SIZE_RATIO: [f32; 6] = [1.8, 4.0 / 3.0, 17.0 / 15.0, 1.0, 14.0 / 15.0, 13.0 / 15.0];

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
        return Some(range.start.saturating_add_signed(delta)..range.end.saturating_add_signed(delta));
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

impl RteDecorations {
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

    pub fn toggle_inline(&mut self, range: std::ops::Range<usize>, command: RteCommand) {
        if range.is_empty() {
            return;
        }
        let all_on = self.inline.iter().any(|m| {
            m.range.start <= range.start
                && m.range.end >= range.end
                && match command {
                    RteCommand::Bold => m.bold,
                    RteCommand::Italic => m.italic,
                    RteCommand::Strikethrough => m.strike,
                    RteCommand::Link => m.link,
                    _ => false,
                }
        });
        match command {
            RteCommand::Bold | RteCommand::Italic | RteCommand::Strikethrough | RteCommand::Link => {
                if all_on {
                    for mark in &mut self.inline {
                        if ranges_overlap(&mark.range, &range) {
                            match command {
                                RteCommand::Bold => mark.bold = false,
                                RteCommand::Italic => mark.italic = false,
                                RteCommand::Strikethrough => mark.strike = false,
                                RteCommand::Link => mark.link = false,
                                _ => {}
                            }
                        }
                    }
                    self.inline
                        .retain(|m| m.bold || m.italic || m.strike || m.link);
                } else {
                    self.inline.push(InlineMark {
                        range,
                        bold: matches!(command, RteCommand::Bold),
                        italic: matches!(command, RteCommand::Italic),
                        strike: matches!(command, RteCommand::Strikethrough),
                        link: matches!(command, RteCommand::Link),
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
        assert_eq!(RteCommand::default_heading(), RteCommand::Heading(1));
    }

    #[test]
    fn clamp_unlimited_keeps_all() {
        let long = "a".repeat(1500);
        assert_eq!(clamp_chars(&long, None).len(), 1500);
        assert_eq!(insert_chars(&long, long.len(), "x", None).unwrap().chars().count(), 1501);
    }

    #[test]
    fn clamp_refuses_chars_past_max() {
        let full: String = "a".repeat(1000);
        assert_eq!(insert_chars(&full, full.len(), "x", Some(1000)), None);
        assert_eq!(clamp_chars(&(full.clone() + "zzz"), Some(1000)).chars().count(), 1000);
    }

    #[test]
    fn insert_accepts_up_to_remaining() {
        let note: String = "b".repeat(998);
        let out = insert_chars(&note, note.len(), "xyz", Some(1000)).unwrap();
        assert_eq!(char_len(&out), 1000);
        assert!(out.ends_with("xy"));
        assert!(!out.ends_with("xyz"));
    }

    #[test]
    fn prefix_decorations_do_not_add_characters() {
        let text = "ab";
        let mut d = RteDecorations::default();
        d.toggle_list(text, 0..2, ListKind::Bullet);
        assert_eq!(char_len(text), 2);
        assert_eq!(d.bullet_ranges(), vec![0..2]);
    }

    #[test]
    fn numbered_labels_restart_after_gap() {
        let text = "a\nb\nc";
        let mut d = RteDecorations::default();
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
        let mut d = RteDecorations::default();
        d.toggle_heading(text, 0..5, 1);
        assert_eq!(d.blocks[0].heading, Some(1));
        d.toggle_heading(text, 0..5, 2);
        assert_eq!(d.blocks[0].heading, Some(2));
        d.toggle_heading(text, 0..5, 2);
        assert_eq!(d.blocks[0].heading, None);
    }

    #[test]
    fn inline_toggle_and_clear() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..4, RteCommand::Bold);
        assert!(d.inline[0].bold);
        d.toggle_inline(0..4, RteCommand::Bold);
        assert!(d.inline.is_empty());
        d.toggle_inline(0..4, RteCommand::Italic);
        d.toggle_inline(0..4, RteCommand::Link);
        d.clear_range(0..4);
        assert!(d.inline.is_empty());
    }

    #[test]
    fn link_empty_selection_is_noop() {
        let mut d = RteDecorations::default();
        d.toggle_inline(3..3, RteCommand::Link);
        assert!(d.inline.is_empty());
    }

    #[test]
    fn sticky_applies_to_inserted_range() {
        let mut d = RteDecorations::default();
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
        let mut d = RteDecorations::default();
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
