//! Model thuần dữ liệu cho rich-text decoration, range Unicode và block/list style. Crate liên quan: `components`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::ops::Range;

/// Optional Unicode-scalar cap. `None` means unlimited (RTE default).
pub fn clamp_chars(text: &str, max: Option<usize>) -> String {
    match max {
        Some(n) => text.chars().take(n).collect(),
        None => text.to_string(),
    }
}

/// Hàm `char_len` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `char_len` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn char_len(text: &str) -> usize {
    text.chars().count()
}

/// Hàm `insert_chars` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `insert_chars` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

/// Enum `RteCommand` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `RteCommand` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RteCommand {
    Bold,
    Italic,
    BulletList,
    OrderedList,
    Link,
    Strikethrough,
    IndentList,
    ClearFormatting,
    FontSize(u8),
}

/// Enum `ListKind` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `ListKind` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListKind {
    #[default]
    None,
    Bullet,
    Numbered,
}

/// Kiểu `StickyStyle` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `StickyStyle` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StickyStyle {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
}

/// Per-line block style. Identity is the **row index** in `RteDecorations::lines`, not a byte range.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockMark {
    pub list: ListKind,
    pub indent: bool,
}

/// Kiểu `RteDecorations` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `RteDecorations` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RteDecorations {
    pub bold: Vec<Range<usize>>,
    pub italic: Vec<Range<usize>>,
    pub strike: Vec<Range<usize>>,
    pub link: Vec<Range<usize>>,
    /// Source of truth for list / indent: one entry per buffer row (0, 1, …).
    pub lines: Vec<BlockMark>,
}

/// Hàm `floor_char_boundary` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `floor_char_boundary` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn floor_char_boundary(s: &str, mut i: usize) -> usize {
    if i >= s.len() {
        return s.len();
    }
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Hàm `line_bounds` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `line_bounds` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn line_bounds(text: &str, offset: usize) -> Range<usize> {
    let offset = floor_char_boundary(text, offset.min(text.len()));
    let start = text[..offset].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = text[offset..]
        .find('\n')
        .map(|i| offset + i)
        .unwrap_or(text.len());
    start..end
}

/// Hàm `line_count` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `line_count` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn line_count(text: &str) -> usize {
    text.bytes().filter(|&b| b == b'\n').count() + 1
}

/// Hàm `row_at` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `row_at` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn row_at(text: &str, offset: usize) -> usize {
    let offset = floor_char_boundary(text, offset.min(text.len()));
    text[..offset].bytes().filter(|&b| b == b'\n').count()
}

/// Hàm `line_byte_range` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `line_byte_range` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn line_byte_range(text: &str, row: usize) -> Range<usize> {
    let mut start = 0;
    let mut current = 0;
    for (i, b) in text.bytes().enumerate() {
        if b == b'\n' {
            if current == row {
                return start..i;
            }
            current += 1;
            start = i + 1;
        }
    }
    if current == row {
        start..text.len()
    } else {
        text.len()..text.len()
    }
}

/// Inclusive row indices covered by `range` (caret → that line; non-empty → every covered line).
pub fn rows_touched(text: &str, range: Range<usize>) -> std::ops::RangeInclusive<usize> {
    let start = floor_char_boundary(text, range.start.min(text.len()));
    let end = floor_char_boundary(text, range.end.min(text.len()));
    let first = row_at(text, start);
    let last = if end > start {
        row_at(text, end)
    } else {
        first
    };
    first..=last
}

// Hàm `adjust_range` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `adjust_range` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn adjust_range(range: Range<usize>, edit: Range<usize>, new_len: usize) -> Option<Range<usize>> {
    let insert_only = edit.is_empty() && new_len > 0;
    if insert_only {
        let at = edit.start;
        if at < range.start {
            return Some(range.start + new_len..range.end + new_len);
        }
        if at <= range.end {
            return Some(range.start..range.end + new_len);
        }
        return Some(range);
    }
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
    if start >= end { None } else { Some(start..end) }
}

// Hàm `union_interval` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `union_interval` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn union_interval(list: &mut Vec<Range<usize>>, r: Range<usize>) {
    if r.is_empty() {
        return;
    }
    let mut i = 0;
    while i < list.len() && list[i].end < r.start {
        i += 1;
    }
    let from = i;
    let mut start = r.start;
    let mut end = r.end;
    while i < list.len() && list[i].start <= end {
        start = start.min(list[i].start);
        end = end.max(list[i].end);
        i += 1;
    }
    list.splice(from..i, std::iter::once(start..end));
}

// Hàm `subtract_interval` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `subtract_interval` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn subtract_interval(list: &mut Vec<Range<usize>>, r: Range<usize>) {
    if r.is_empty() {
        return;
    }
    let mut i = 0;
    while i < list.len() && list[i].end <= r.start {
        i += 1;
    }
    let from = i;
    let mut replacements = Vec::new();
    while i < list.len() && list[i].start < r.end {
        let cur = list[i].clone();
        if cur.start < r.start {
            replacements.push(cur.start..r.start);
        }
        if cur.end > r.end {
            replacements.push(r.end..cur.end);
        }
        i += 1;
    }
    list.splice(from..i, replacements);
}

// Hàm `coalesce` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `coalesce` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn coalesce(list: &mut Vec<Range<usize>>) {
    if list.len() < 2 {
        return;
    }
    let mut w = 0;
    for r in 1..list.len() {
        if list[w].end >= list[r].start {
            list[w].end = list[w].end.max(list[r].end);
        } else {
            w += 1;
            list[w] = list[r].clone();
        }
    }
    list.truncate(w + 1);
}

// Hàm `adjust_list` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `adjust_list` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn adjust_list(list: &mut Vec<Range<usize>>, edit: Range<usize>, new_len: usize) {
    *list = list
        .drain(..)
        .filter_map(|range| adjust_range(range, edit.clone(), new_len))
        .collect();
    coalesce(list);
}

// Hàm `caret_in` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `caret_in` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn caret_in(list: &[Range<usize>], offset: usize) -> bool {
    list.iter()
        .any(|r| !r.is_empty() && r.start <= offset && offset <= r.end)
}

// Hàm `range_fully_covered` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `range_fully_covered` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn range_fully_covered(list: &[Range<usize>], range: Range<usize>) -> bool {
    if range.is_empty() {
        return false;
    }
    let mut pos = range.start;
    for r in list {
        if r.end <= pos {
            continue;
        }
        if r.start > pos {
            return false;
        }
        pos = r.end;
        if pos >= range.end {
            return true;
        }
    }
    false
}

// Khối `impl` liên kết hành vi của `RteDecorations` với các trait hoặc method được khai báo bên trong.
impl RteDecorations {
    /// Hàm `ensure_lines` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `ensure_lines` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn ensure_lines(&mut self, text: &str) {
        let n = line_count(text);
        if self.lines.len() < n {
            self.lines.resize(n, BlockMark::default());
        } else if self.lines.len() > n {
            self.lines.truncate(n);
        }
    }

    /// Hàm `adjust_edit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `adjust_edit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn adjust_edit(&mut self, edit: Range<usize>, inserted: &str, old_text: &str) {
        let new_len = inserted.len();
        adjust_list(&mut self.bold, edit.clone(), new_len);
        adjust_list(&mut self.italic, edit.clone(), new_len);
        adjust_list(&mut self.strike, edit.clone(), new_len);
        adjust_list(&mut self.link, edit.clone(), new_len);
        self.adjust_line_rows(old_text, edit, inserted);
    }

    /// Shift/insert/remove row slots when newlines are added or removed.
    /// Row identity is updated **before** `ensure_lines` length alignment.
    fn adjust_line_rows(&mut self, old_text: &str, edit: Range<usize>, inserted: &str) {
        self.ensure_lines(old_text);
        let start = floor_char_boundary(old_text, edit.start.min(old_text.len()));
        let end = floor_char_boundary(old_text, edit.end.min(old_text.len()));
        let deleted = &old_text[start..end];
        let ins_nl = bytecount_nl(inserted);
        let del_nl = bytecount_nl(deleted);
        if ins_nl == 0 && del_nl == 0 {
            return;
        }
        let row = row_at(old_text, start);

        // Merge: keep the upper line’s BlockMark; drop one slot per deleted newline.
        for _ in 0..del_nl {
            let idx = row + 1;
            if idx < self.lines.len() {
                self.lines.remove(idx);
            }
        }

        if ins_nl > 0 {
            let at_line_start =
                start == 0 || old_text.as_bytes().get(start.saturating_sub(1)) == Some(&b'\n');
            let at_line_end = start == line_bounds(old_text, start).end;
            if at_line_end {
                // Empty line is both start and end: treat as line-end (new default after).
                for _ in 0..ins_nl {
                    self.lines
                        .insert((row + 1).min(self.lines.len()), BlockMark::default());
                }
            } else if at_line_start {
                for _ in 0..ins_nl {
                    self.lines.insert(row, BlockMark::default());
                }
            } else {
                let src = self.lines.get(row).cloned().unwrap_or_default();
                let continuation = BlockMark {
                    list: src.list,
                    indent: src.indent,
                };
                for i in 0..ins_nl {
                    self.lines.insert(row + 1 + i, continuation.clone());
                }
            }
        }

        let new_count = line_count(old_text) + ins_nl - del_nl;
        if self.lines.len() < new_count {
            self.lines.resize(new_count, BlockMark::default());
        } else if self.lines.len() > new_count {
            self.lines.truncate(new_count);
        }
    }

    /// Hàm `apply_sticky` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `apply_sticky` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn apply_sticky(&mut self, range: Range<usize>, sticky: StickyStyle) {
        if range.is_empty() || !(sticky.bold || sticky.italic || sticky.strike) {
            return;
        }
        if sticky.bold {
            union_interval(&mut self.bold, range.clone());
        }
        if sticky.italic {
            union_interval(&mut self.italic, range.clone());
        }
        if sticky.strike {
            union_interval(&mut self.strike, range);
        }
    }

    // Hàm `line_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `line_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn line_mut(&mut self, text: &str, row: usize) -> &mut BlockMark {
        self.ensure_lines(text);
        if row >= self.lines.len() {
            self.lines.resize(row + 1, BlockMark::default());
        }
        &mut self.lines[row]
    }

    // Hàm `flag_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `flag_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn flag_mut(&mut self, command: RteCommand) -> Option<&mut Vec<Range<usize>>> {
        match command {
            RteCommand::Bold => Some(&mut self.bold),
            RteCommand::Italic => Some(&mut self.italic),
            RteCommand::Strikethrough => Some(&mut self.strike),
            RteCommand::Link => Some(&mut self.link),
            _ => None,
        }
    }

    /// `toolbar_on`: selection uniformly has the flag → subtract; otherwise union.
    pub fn toggle_inline(&mut self, range: Range<usize>, command: RteCommand, toolbar_on: bool) {
        if range.is_empty() {
            return;
        }
        let Some(list) = self.flag_mut(command) else {
            return;
        };
        if toolbar_on {
            subtract_interval(list, range);
        } else {
            union_interval(list, range);
        }
    }

    /// Hàm `toggle_list` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `toggle_list` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn toggle_list(&mut self, text: &str, selection: Range<usize>, kind: ListKind) {
        self.ensure_lines(text);
        for row in rows_touched(text, selection) {
            let block = self.line_mut(text, row);
            if block.list == kind {
                block.list = ListKind::None;
            } else {
                block.list = kind;
            }
        }
    }

    /// Hàm `toggle_indent` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `toggle_indent` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn toggle_indent(&mut self, text: &str, selection: Range<usize>) {
        self.ensure_lines(text);
        for row in rows_touched(text, selection) {
            let block = self.line_mut(text, row);
            block.indent = !block.indent;
        }
    }

    /// Hàm `clear_range` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `clear_range` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn clear_range(&mut self, range: Range<usize>) {
        if range.is_empty() {
            self.bold.clear();
            self.italic.clear();
            self.strike.clear();
            self.link.clear();
            for line in &mut self.lines {
                *line = BlockMark::default();
            }
            return;
        }
        subtract_interval(&mut self.bold, range.clone());
        subtract_interval(&mut self.italic, range.clone());
        subtract_interval(&mut self.strike, range.clone());
        subtract_interval(&mut self.link, range);
    }

    /// Hàm `clear_range_in` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `clear_range_in` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn clear_range_in(&mut self, text: &str, range: Range<usize>) {
        if range.is_empty() {
            self.clear_range(range);
            return;
        }
        self.clear_range(range.clone());
        self.ensure_lines(text);
        for row in rows_touched(text, range) {
            if let Some(line) = self.lines.get_mut(row) {
                *line = BlockMark::default();
            }
        }
    }

    /// Hàm `numbered_labels` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `numbered_labels` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn numbered_labels(&self, text: &str) -> Vec<(Range<usize>, String)> {
        let n_lines = line_count(text);
        let mut out = Vec::new();
        let mut n = 0u32;
        let mut prev_numbered = false;
        for row in 0..n_lines {
            let numbered = self
                .lines
                .get(row)
                .is_some_and(|b| b.list == ListKind::Numbered);
            if !numbered {
                prev_numbered = false;
                continue;
            }
            if prev_numbered {
                n += 1;
            } else {
                n = 1;
            }
            prev_numbered = true;
            out.push((line_byte_range(text, row), format!("{n}.")));
        }
        out
    }

    /// Hàm `first_list_kind` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `first_list_kind` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn first_list_kind(&self) -> ListKind {
        self.lines.first().map(|b| b.list).unwrap_or(ListKind::None)
    }

    /// Hàm `bullet_ranges` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `bullet_ranges` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn bullet_ranges(&self, text: &str) -> Vec<Range<usize>> {
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, b)| b.list == ListKind::Bullet)
            .map(|(row, _)| line_byte_range(text, row))
            .collect()
    }

    /// Hàm `inline_active` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `inline_active` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn inline_active(&self, range: Range<usize>, sticky: StickyStyle) -> StickyStyle {
        if range.is_empty() {
            let offset = range.start;
            return StickyStyle {
                bold: sticky.bold || caret_in(&self.bold, offset),
                italic: sticky.italic || caret_in(&self.italic, offset),
                strike: sticky.strike || caret_in(&self.strike, offset),
            };
        }
        StickyStyle {
            bold: range_fully_covered(&self.bold, range.clone()),
            italic: range_fully_covered(&self.italic, range.clone()),
            strike: range_fully_covered(&self.strike, range),
        }
    }

    /// Hàm `link_active` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `link_active` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn link_active(&self, range: Range<usize>) -> bool {
        if range.is_empty() {
            caret_in(&self.link, range.start)
        } else {
            range_fully_covered(&self.link, range)
        }
    }

    /// Hàm `block_active` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `block_active` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn block_active(&self, text: &str, selection: Range<usize>) -> BlockMark {
        let mut list: Option<ListKind> = None;
        let mut indent: Option<bool> = None;
        for row in rows_touched(text, selection) {
            let block = self.lines.get(row);
            let l = block.map(|b| b.list).unwrap_or(ListKind::None);
            let i = block.is_some_and(|b| b.indent);
            list = match list {
                None => Some(l),
                Some(prev) if prev == l => Some(prev),
                _ => Some(ListKind::None),
            };
            indent = match indent {
                None => Some(i),
                Some(prev) if prev == i => Some(prev),
                _ => Some(false),
            };
        }
        BlockMark {
            list: list.unwrap_or(ListKind::None),
            indent: indent.unwrap_or(false),
        }
    }
}

// Hàm `bytecount_nl` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `bytecount_nl` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn bytecount_nl(s: &str) -> usize {
    s.bytes().filter(|&b| b == b'\n').count()
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::*;

    // Hàm `row_at_and_rows_touched_after_vietnamese_three_byte_char` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `row_at_and_rows_touched_after_vietnamese_three_byte_char` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn row_at_and_rows_touched_after_vietnamese_three_byte_char() {
        let text = "ễ";
        assert_eq!(text.len(), 3);
        assert_eq!(row_at(text, 3), 0);
        assert_eq!(row_at(text, 1), 0);
        assert_eq!(row_at(text, 2), 0);
        assert_eq!(*rows_touched(text, 3..3).start(), 0);
        assert_eq!(*rows_touched(text, 0..3).end(), 0);
        let two = "a\nễ";
        let end = two.len();
        assert_eq!(end, 5);
        assert_eq!(row_at(two, end), 1);
        assert_eq!(rows_touched(two, end..end), 1..=1);
        assert_eq!(rows_touched(two, 2..end), 1..=1);
        let mut d = RteDecorations::default();
        d.toggle_list(two, 2..end, ListKind::Bullet);
        let block = d.block_active(two, end..end);
        assert_eq!(block.list, ListKind::Bullet);
    }

    // Hàm `line_bounds_floors_offset_inside_multibyte_char` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `line_bounds_floors_offset_inside_multibyte_char` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn line_bounds_floors_offset_inside_multibyte_char() {
        let text = "xễy";
        assert_eq!(text.len(), 5);
        assert_eq!(line_bounds(text, 2), 0..5);
        assert_eq!(line_bounds(text, 3), 0..5);
    }

    // Hàm `insert_and_clamp_count_unicode_scalars_not_bytes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `insert_and_clamp_count_unicode_scalars_not_bytes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn insert_and_clamp_count_unicode_scalars_not_bytes() {
        let text = "ễễ";
        assert_eq!(text.len(), 6);
        assert_eq!(char_len(text), 2);
        let out = insert_chars(text, 3, "ế", Some(3)).unwrap();
        assert_eq!(out, "ễếễ");
        assert_eq!(char_len(&out), 3);
        assert_eq!(insert_chars(&out, out.len(), "a", Some(3)), None);
        let mid = insert_chars(text, 1, "!", None).unwrap();
        assert_eq!(mid, "!ễễ");
        let many: String = "ễ".repeat(10);
        assert_eq!(clamp_chars(&many, Some(3)).chars().count(), 3);
        assert_eq!(clamp_chars(&many, Some(3)), "ễễễ");
    }

    // Hàm `inline_union_subtract_uses_char_boundary_ranges_for_vietnamese` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `inline_union_subtract_uses_char_boundary_ranges_for_vietnamese` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn inline_union_subtract_uses_char_boundary_ranges_for_vietnamese() {
        let text = "ễễễ";
        let mut d = RteDecorations::default();
        d.toggle_inline(0..6, RteCommand::Bold, false);
        assert_eq!(d.bold, vec![0..6]);
        d.toggle_inline(3..6, RteCommand::Bold, true);
        assert_eq!(d.bold, vec![0..3]);
        d.toggle_inline(3..9, RteCommand::Bold, false);
        assert_eq!(d.bold, vec![0..9]);
        assert_eq!(char_len(text), 3);
    }

    // Hàm `clamp_unlimited_keeps_all` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `clamp_unlimited_keeps_all` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn clamp_unlimited_keeps_all() {
        let long = "a".repeat(1500);
        assert_eq!(clamp_chars(&long, None).len(), 1500);
        assert_eq!(
            insert_chars(&long, long.len(), "x", None)
                .unwrap()
                .chars()
                .count(),
            1501
        );
    }

    // Hàm `clamp_refuses_chars_past_max` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `clamp_refuses_chars_past_max` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn clamp_refuses_chars_past_max() {
        let full: String = "a".repeat(1000);
        assert_eq!(insert_chars(&full, full.len(), "x", Some(1000)), None);
        assert_eq!(
            clamp_chars(&(full.clone() + "zzz"), Some(1000))
                .chars()
                .count(),
            1000
        );
    }

    // Hàm `insert_accepts_up_to_remaining` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `insert_accepts_up_to_remaining` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn insert_accepts_up_to_remaining() {
        let note: String = "b".repeat(998);
        let out = insert_chars(&note, note.len(), "xyz", Some(1000)).unwrap();
        assert_eq!(char_len(&out), 1000);
        assert!(out.ends_with("xy"));
        assert!(!out.ends_with("xyz"));
    }

    // Hàm `prefix_decorations_do_not_add_characters` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `prefix_decorations_do_not_add_characters` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn prefix_decorations_do_not_add_characters() {
        let text = "ab";
        let mut d = RteDecorations::default();
        d.toggle_list(text, 0..2, ListKind::Bullet);
        assert_eq!(char_len(text), 2);
        assert_eq!(d.bullet_ranges(text), vec![0..2]);
    }

    // Hàm `numbered_labels_restart_after_gap` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `numbered_labels_restart_after_gap` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `inline_toggle_and_clear` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `inline_toggle_and_clear` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn inline_toggle_and_clear() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..4, RteCommand::Bold, false);
        assert_eq!(d.bold, vec![0..4]);
        d.toggle_inline(0..4, RteCommand::Bold, true);
        assert!(d.bold.is_empty());
        d.toggle_inline(0..4, RteCommand::Italic, false);
        d.toggle_inline(0..4, RteCommand::Link, false);
        d.clear_range(0..4);
        assert!(d.italic.is_empty() && d.link.is_empty());
    }

    // Hàm `link_empty_selection_is_noop` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `link_empty_selection_is_noop` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn link_empty_selection_is_noop() {
        let mut d = RteDecorations::default();
        d.toggle_inline(3..3, RteCommand::Link, false);
        assert!(d.link.is_empty());
    }

    // Hàm `sticky_applies_to_inserted_range` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `sticky_applies_to_inserted_range` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
        assert_eq!(d.bold, vec![0..3]);
        assert_eq!(d.strike, vec![0..3]);
        assert!(d.italic.is_empty());
    }

    // Hàm `indent_toggles_without_tab_characters` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `indent_toggles_without_tab_characters` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn indent_toggles_without_tab_characters() {
        let text = "item";
        let mut d = RteDecorations::default();
        d.toggle_indent(text, 0..4);
        assert!(d.lines[0].indent);
        assert_eq!(text, "item");
    }

    // Hàm `inline_active_uses_sticky_or_marks` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `inline_active_uses_sticky_or_marks` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn inline_active_uses_sticky_or_marks() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..4, RteCommand::Bold, false);
        let sticky = StickyStyle {
            bold: false,
            italic: true,
            strike: false,
        };
        let at_caret = d.inline_active(2..2, StickyStyle::default());
        assert!(at_caret.bold);
        let with_sticky = d.inline_active(10..10, sticky);
        assert!(with_sticky.italic && !with_sticky.bold);
        d.toggle_inline(0..4, RteCommand::Link, false);
        assert!(d.link_active(0..4));
        assert!(!d.link_active(8..8));
    }

    // Hàm `block_active_reads_line_marks` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `block_active_reads_line_marks` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn block_active_reads_line_marks() {
        let text = "ab\ncd";
        let mut d = RteDecorations::default();
        d.toggle_list(text, 0..2, ListKind::Bullet);
        let first = d.block_active(text, 1..1);
        assert_eq!(first.list, ListKind::Bullet);
        let second = d.block_active(text, 4..4);
        assert_eq!(second.list, ListKind::None);
    }

    // Hàm `bold_and_list_together_without_heading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `bold_and_list_together_without_heading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn bold_and_list_together_without_heading() {
        let text = "hello";
        let mut d = RteDecorations::default();
        d.toggle_inline(0..5, RteCommand::Bold, false);
        d.toggle_list(text, 0..5, ListKind::Bullet);
        assert_eq!(d.bold, vec![0..5]);
        assert_eq!(d.lines[0].list, ListKind::Bullet);
    }

    // Hàm `bullet_and_numbered_remain_exclusive` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `bullet_and_numbered_remain_exclusive` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn bullet_and_numbered_remain_exclusive() {
        let text = "hello";
        let mut d = RteDecorations::default();
        d.toggle_list(text, 0..5, ListKind::Bullet);
        d.toggle_list(text, 0..5, ListKind::Numbered);
        assert_eq!(d.lines[0].list, ListKind::Numbered);
        assert_eq!(d.bullet_ranges(text).len(), 0);
    }

    // Hàm `mid_line_split_copies_list_and_indent` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `mid_line_split_copies_list_and_indent` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn mid_line_split_copies_list_and_indent() {
        let text = "hello";
        let mut d = RteDecorations::default();
        d.toggle_list(text, 0..5, ListKind::Bullet);
        d.toggle_indent(text, 0..5);
        d.adjust_edit(3..3, "\n", text);
        assert_eq!(d.lines.len(), 2);
        assert_eq!(d.lines[0].list, ListKind::Bullet);
        assert_eq!(d.lines[1].list, ListKind::Bullet);
        assert!(d.lines[0].indent && d.lines[1].indent);
    }

    // Hàm `empty_lines_are_first_class_slots` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `empty_lines_are_first_class_slots` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn empty_lines_are_first_class_slots() {
        let text = "a\n\nb";
        let mut d = RteDecorations::default();
        d.ensure_lines(text);
        assert_eq!(line_count(text), 3);
        assert_eq!(d.lines.len(), 3);
        d.toggle_list(text, 2..2, ListKind::Bullet);
        assert_eq!(d.lines[1].list, ListKind::Bullet);
        assert_eq!(d.bullet_ranges(text), vec![2..2]);
    }

    // Hàm `union_overlapping_same_flag_is_one_interval` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `union_overlapping_same_flag_is_one_interval` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn union_overlapping_same_flag_is_one_interval() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..4, RteCommand::Bold, false);
        d.toggle_inline(2..6, RteCommand::Bold, false);
        assert_eq!(d.bold, vec![0..6]);
    }

    // Hàm `union_abutting_merges` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `union_abutting_merges` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn union_abutting_merges() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..2, RteCommand::Bold, false);
        d.toggle_inline(2..4, RteCommand::Bold, false);
        assert_eq!(d.bold, vec![0..4]);
    }

    // Hàm `subtract_hole_from_uniform_run` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `subtract_hole_from_uniform_run` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn subtract_hole_from_uniform_run() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..4, RteCommand::Bold, false);
        d.toggle_inline(1..2, RteCommand::Bold, true);
        assert_eq!(d.bold, vec![0..1, 2..4]);
    }

    // Hàm `mixed_selection_toolbar_off_unions_gaps` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `mixed_selection_toolbar_off_unions_gaps` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn mixed_selection_toolbar_off_unions_gaps() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..2, RteCommand::Bold, false);
        d.toggle_inline(4..6, RteCommand::Bold, false);
        d.toggle_inline(0..6, RteCommand::Bold, false);
        assert_eq!(d.bold, vec![0..6]);
    }

    // Hàm `mixed_selection_is_not_uniform` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `mixed_selection_is_not_uniform` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn mixed_selection_is_not_uniform() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..2, RteCommand::Bold, false);
        d.toggle_inline(4..6, RteCommand::Bold, false);
        assert!(!d.inline_active(0..6, StickyStyle::default()).bold);
    }

    // Hàm `insert_at_run_end_grows_the_run` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `insert_at_run_end_grows_the_run` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn insert_at_run_end_grows_the_run() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..4, RteCommand::Bold, false);
        d.adjust_edit(4..4, "xx", "abcd");
        assert_eq!(d.bold, vec![0..6]);
    }

    // Hàm `different_flags_may_overlap` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `different_flags_may_overlap` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn different_flags_may_overlap() {
        let mut d = RteDecorations::default();
        d.toggle_inline(0..4, RteCommand::Bold, false);
        d.toggle_inline(2..6, RteCommand::Italic, false);
        assert_eq!(d.bold, vec![0..4]);
        assert_eq!(d.italic, vec![2..6]);
    }
}
