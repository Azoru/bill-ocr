//! Component RichTextEditor: giữ EditorState, đồng bộ text/decoration và render toolbar. Crate liên quan: `components`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::ops::Range;
use std::rc::Rc;

use app_assets::{AppIcon, IconName};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Selectable as _,
    button::{Button, ButtonVariants as _, DropdownButton, Toggle, ToggleVariants as _},
    h_flex,
    input::{
        Editor, EditorState, GutterStyle, InlayHintProvider, InputEditsEvent, InputEvent,
        LineDecoration, LineDecorationCollection, LineDecorationProvider, Rope, TextDecoration,
        TextDecorationCollection,
    },
    label::Label,
    menu::PopupMenuItem,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use lsp_types::{InlayHint, InlayHintKind, InlayHintLabel, Position};

use crate::IconButton;
use crate::rte_model::{
    ListKind, RteCommand, RteDecorations, StickyStyle, char_len, clamp_chars, line_byte_range,
};

// Alias `RteOnCommand` đặt tên miền cho một kiểu kỹ thuật để các hàm trong module dễ đọc và nhất quán hơn.
// Usage: dùng `RteOnCommand` thay cho kiểu nền trong chữ ký hàm và các cấu trúc dữ liệu liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
type RteOnCommand = Rc<dyn Fn(RteCommand, &mut Window, &mut App) + 'static>;

/// Hằng `FONT_SIZES` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `FONT_SIZES` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const FONT_SIZES: &[u8] = &[8, 9, 10, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72];

/// Enum `RichTextEditorEvent` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `RichTextEditorEvent` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub enum RichTextEditorEvent {
    Change,
}

/// Kiểu `RichTextEditor` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `RichTextEditor` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct RichTextEditor {
    editor: Entity<EditorState>,
    styles: TextDecorationCollection,
    _lines: LineDecorationCollection,
    _change: Subscription,
    _edits: Subscription,
    _observe: Subscription,
    decorations: RteDecorations,
    sticky: StickyStyle,
    applying: bool,
    last_len: usize,
    committed: String,
    char_cap: Option<usize>,
    prefix: &'static str,
    instance_id: u64,
    placeholder: SharedString,
    toolbar: ToolbarState,
    font_size: u8,
}

// Kiểu `RteInlays` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `RteInlays` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct RteInlays(WeakEntity<RichTextEditor>);

// Khối `impl` liên kết hành vi của `RteInlays` với các trait hoặc method được khai báo bên trong.
impl InlayHintProvider for RteInlays {
    // Hàm `inlay_hints` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `inlay_hints` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn inlay_hints(
        &self,
        text: &Rope,
        _: Range<usize>,
        _: &mut Window,
        cx: &mut App,
    ) -> Task<Result<Vec<InlayHint>, anyhow::Error>> {
        let hints = self
            .0
            .upgrade()
            .map(|view| view.read(cx).prefix_hints(&text.to_string()))
            .unwrap_or_default();
        Task::ready(Ok(hints))
    }
}

// Kiểu `RteLines` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `RteLines` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct RteLines(WeakEntity<RichTextEditor>);

// Khối `impl` liên kết hành vi của `RteLines` với các trait hoặc method được khai báo bên trong.
impl LineDecorationProvider for RteLines {
    // Hàm `line_decorations` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `line_decorations` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn line_decorations(&self, rows: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        let Some(view) = self.0.upgrade() else {
            return Vec::new();
        };
        let view = view.read(cx);
        let muted = cx.theme().muted_foreground.opacity(0.2);
        let mut out = Vec::new();
        for row in rows {
            if view.decorations.lines.get(row).is_some_and(|b| b.indent) {
                out.push(LineDecoration::new(row).with_background(muted));
            }
        }
        out
    }
}

// Khối `impl` liên kết hành vi của `RichTextEditor` với các trait hoặc method được khai báo bên trong.
impl RichTextEditor {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // tracing::info!(
        //     target: "components::rte",
        //     marker = "rte_source_build",
        //     module = "components::rte_view",
        //     package_version = env!("CARGO_PKG_VERSION"),
        //     "RichTextEditor source build marker"
        // );
        let view = cx.weak_entity();
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .searchable(false)
                .placeholder("Ghi chú")
        });
        editor.update(cx, |state, cx| {
            state.set_soft_wrap(true, window, cx);
        });
        let styles = editor.update(cx, |state, cx| {
            state.create_decorations_collection(Vec::new(), cx)
        });
        let _lines = editor.update(cx, |state, cx| {
            state.create_line_decorations_collection(Rc::new(RteLines(view.clone())), cx)
        });
        editor.update(cx, |state, _| {
            state.lsp_mut().inlay_hint_provider = Some(Rc::new(RteInlays(view)));
        });
        let _change = cx.subscribe(&editor, |this, editor, event: &InputEvent, cx| {
            if this.applying {
                return;
            }
            if matches!(event, InputEvent::Change) {
                this.sync_from_editor(&editor, cx);
            }
        });
        let _edits = cx.subscribe(&editor, |this, editor, event: &InputEditsEvent, cx| {
            if this.applying {
                return;
            }
            this.apply_edits(event, &editor, cx);
        });
        let _observe = cx.observe(&editor, |this, _, cx| {
            this.refresh_toolbar(cx);
            cx.notify();
        });
        Self {
            editor,
            styles,
            _lines,
            _change,
            _edits,
            _observe,
            decorations: RteDecorations::default(),
            sticky: StickyStyle::default(),
            applying: false,
            last_len: 0,
            committed: String::new(),
            char_cap: None,
            prefix: "rte",
            instance_id: 0,
            placeholder: SharedString::from("Ghi chú"),
            toolbar: ToolbarState::default(),
            font_size: 14,
        }
    }

    /// Hàm `editor` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `editor` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn editor(&self) -> &Entity<EditorState> {
        &self.editor
    }

    /// Hàm `sticky` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `sticky` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn sticky(&self) -> StickyStyle {
        self.sticky
    }

    /// Hàm `decorations` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `decorations` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn decorations(&self) -> &RteDecorations {
        &self.decorations
    }

    /// Hàm `text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn text(&self, cx: &App) -> String {
        self.editor.read(cx).value().to_string()
    }

    /// Hàm `char_cap` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `char_cap` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn char_cap(&self) -> Option<usize> {
        self.char_cap
    }

    /// Hàm `set_char_cap` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_char_cap` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_char_cap(&mut self, max: Option<usize>, cx: &mut Context<Self>) {
        self.char_cap = max;
        cx.notify();
    }

    /// Hàm `set_id_prefix` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_id_prefix` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_id_prefix(&mut self, prefix: &'static str, cx: &mut Context<Self>) {
        self.prefix = prefix;
        cx.notify();
    }

    /// Hàm `set_instance_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_instance_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_instance_id(&mut self, id: u64, cx: &mut Context<Self>) {
        self.instance_id = id;
        cx.notify();
    }

    /// Hàm `set_placeholder` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_placeholder` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }

    /// Hàm `load` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `load` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn load(
        &mut self,
        text: impl Into<String>,
        decorations: RteDecorations,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = clamp_chars(&text.into(), self.char_cap);
        self.decorations = decorations;
        self.decorations.ensure_lines(&text);
        self.sticky = StickyStyle::default();
        self.push_value(&text, window, cx);
        self.last_len = text.len();
        self.committed = text;
        self.paint_decorations(cx);
        self.refresh_toolbar(cx);
        cx.notify();
    }

    /// Hàm `pull_for_test` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `pull_for_test` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn pull_for_test(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.last_len = 0;
        let editor = self.editor.clone();
        self.sync_from_editor(&editor, cx);
        if let Some(max) = self.char_cap
            && char_len(&editor.read(cx).value()) > max
        {
            let text = editor.read(cx).value().to_string();
            let revert = if char_len(&self.committed) >= max {
                self.committed.clone()
            } else {
                clamp_chars(&text, Some(max))
            };
            self.push_value(&revert, window, cx);
            self.last_len = revert.len();
            self.committed = revert;
        }
    }

    /// Hàm `apply_command` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `apply_command` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn apply_command(&mut self, command: RteCommand, cx: &mut Context<Self>) {
        self.refresh_toolbar(cx);
        let range = self.editor.read(cx).selected_range();
        let empty = range.is_empty();
        if matches!(
            command,
            RteCommand::Bold | RteCommand::Italic | RteCommand::Strikethrough
        ) && empty
        {
            match command {
                RteCommand::Bold => self.sticky.bold = !self.sticky.bold,
                RteCommand::Italic => self.sticky.italic = !self.sticky.italic,
                RteCommand::Strikethrough => self.sticky.strike = !self.sticky.strike,
                _ => {}
            }
            if matches!(command, RteCommand::Bold) && self.sticky.bold {
                self.paint_decorations(cx);
            }
            self.refresh_toolbar(cx);
            cx.notify();
            return;
        }
        if matches!(command, RteCommand::Link) && empty {
            return;
        }
        let text = self.editor.read(cx).value().to_string();
        match command {
            RteCommand::Bold
            | RteCommand::Italic
            | RteCommand::Strikethrough
            | RteCommand::Link => {
                let toolbar_on = match command {
                    RteCommand::Bold => self.toolbar.bold,
                    RteCommand::Italic => self.toolbar.italic,
                    RteCommand::Strikethrough => self.toolbar.strike,
                    RteCommand::Link => self.toolbar.link,
                    _ => false,
                };
                self.decorations
                    .toggle_inline(range.clone(), command, toolbar_on);
            }
            RteCommand::BulletList => self.decorations.toggle_list(&text, range, ListKind::Bullet),
            RteCommand::OrderedList => {
                self.decorations
                    .toggle_list(&text, range, ListKind::Numbered)
            }
            RteCommand::IndentList => self.decorations.toggle_indent(&text, range),
            RteCommand::ClearFormatting => {
                self.decorations.clear_range_in(&text, range);
                self.sticky = StickyStyle::default();
            }
            RteCommand::FontSize(size) => {
                // let old = self.font_size;
                let accepted = FONT_SIZES.contains(&size);
                if accepted {
                    self.font_size = size;
                }
                // tracing::info!(
                //     target: "components::rte",
                //     marker = "font_size_command",
                //     instance_id = self.instance_id,
                //     old,
                //     new = size,
                //     accepted,
                //     "RteCommand::FontSize handled"
                // );
            }
        }
        self.paint_decorations(cx);
        self.refresh_toolbar(cx);
        self.editor.update(cx, |state, cx| state.refresh(cx));
        cx.emit(RichTextEditorEvent::Change);
        cx.notify();
    }

    // Hàm `refresh_toolbar` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `refresh_toolbar` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn refresh_toolbar(&mut self, cx: &App) {
        let editor = self.editor.read(cx);
        let range = editor.selected_range();
        let text = editor.value().to_string();
        let inline = self.decorations.inline_active(range.clone(), self.sticky);
        let link = self.decorations.link_active(range.clone());
        let block = self.decorations.block_active(&text, range.clone());
        self.toolbar.bold = inline.bold;
        self.toolbar.italic = inline.italic;
        self.toolbar.strike = inline.strike;
        self.toolbar.link = link;
        self.toolbar.link_disabled = range.is_empty();
        self.toolbar.ul = block.list == ListKind::Bullet;
        self.toolbar.ol = block.list == ListKind::Numbered;
        self.toolbar.indent = block.indent;
    }

    // Hàm `prefix_hints` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `prefix_hints` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn prefix_hints(&self, text: &str) -> Vec<InlayHint> {
        let d = &self.decorations;
        let mut hints = Vec::new();
        for range in d.bullet_ranges(text) {
            hints.push(inlay_at(text, range.start, "• "));
        }
        for (range, label) in d.numbered_labels(text) {
            hints.push(inlay_at(text, range.start, &format!("{label} ")));
        }
        for (row, block) in d.lines.iter().enumerate() {
            if block.indent {
                hints.push(inlay_at(text, line_byte_range(text, row).start, "    "));
            }
        }
        hints
    }

    // Hàm `push_value` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `push_value` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn push_value(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.applying = true;
        self.editor.update(cx, |state, cx| {
            state.set_value(text, window, cx);
        });
        self.applying = false;
    }

    // Hàm `clamped_over_cap` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `clamped_over_cap` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn clamped_over_cap(&self, text: &str, max: usize) -> String {
        if char_len(&self.committed) >= max {
            self.committed.clone()
        } else {
            clamp_chars(text, Some(max))
        }
    }

    // Hàm `revert_over_cap` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `revert_over_cap` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn revert_over_cap(
        &mut self,
        editor: Entity<EditorState>,
        clamped: String,
        cx: &mut Context<Self>,
    ) {
        self.applying = true;
        cx.spawn(async move |this, cx| {
            this.update_in(cx, |this, window, cx| {
                editor.update(cx, |state, cx| {
                    state.set_value(clamped, window, cx);
                });
                this.last_len = this.editor.read(cx).value().len();
                this.applying = false;
                this.paint_decorations(cx);
            })
            .ok();
        })
        .detach();
    }

    // Hàm `sync_from_editor` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `sync_from_editor` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn sync_from_editor(&mut self, editor: &Entity<EditorState>, cx: &mut Context<Self>) {
        let mut text = editor.read(cx).value().to_string();
        if let Some(max) = self.char_cap
            && char_len(&text) > max
        {
            text = self.clamped_over_cap(&text, max);
            self.revert_over_cap(editor.clone(), text.clone(), cx);
        }
        let new_len = text.len();
        if new_len > self.last_len {
            let sticky = self.sticky;
            self.decorations
                .apply_sticky(self.last_len..new_len, sticky);
        }
        self.last_len = new_len.min(text.len());
        if self.char_cap.is_none_or(|max| char_len(&text) <= max) {
            self.committed = text;
        }
        cx.emit(RichTextEditorEvent::Change);
        self.refresh_toolbar(cx);
        self.paint_decorations(cx);
        cx.notify();
    }

    // Hàm `apply_edits` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `apply_edits` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn apply_edits(
        &mut self,
        event: &InputEditsEvent,
        editor: &Entity<EditorState>,
        cx: &mut Context<Self>,
    ) {
        let sticky = self.sticky;
        let mut shadow = self.committed.clone();
        let new_value = editor.read(cx).value().to_string();
        for (edit, _after) in event.edits() {
            let range = edit.start_byte..edit.old_end_byte;
            let inserted = new_value
                .get(edit.start_byte..edit.new_end_byte)
                .unwrap_or("")
                .to_string();
            self.decorations
                .adjust_edit(range.clone(), &inserted, &shadow);
            if !inserted.is_empty() {
                self.decorations
                    .apply_sticky(edit.start_byte..edit.new_end_byte, sticky);
            }
            let start = range.start.min(shadow.len());
            let end = range.end.min(shadow.len());
            let mut next = String::with_capacity(shadow.len() + inserted.len());
            next.push_str(&shadow[..start]);
            next.push_str(&inserted);
            next.push_str(&shadow[end..]);
            shadow = next;
        }
        if let Some(max) = self.char_cap
            && char_len(&editor.read(cx).value()) > max
        {
            let text = editor.read(cx).value().to_string();
            let clamped = self.clamped_over_cap(&text, max);
            self.revert_over_cap(editor.clone(), clamped, cx);
        }
        self.last_len = editor.read(cx).value().len();
        self.refresh_toolbar(cx);
        self.paint_decorations(cx);
        cx.emit(RichTextEditorEvent::Change);
        cx.notify();
    }

    // Hàm `paint_decorations` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `paint_decorations` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn paint_decorations(&mut self, cx: &mut App) {
        let mut decorations = Vec::new();
        for range in &self.decorations.bold {
            decorations.push(TextDecoration::new(
                range.clone(),
                inline_style(true, false, false, false),
            ));
        }
        for range in &self.decorations.italic {
            decorations.push(TextDecoration::new(
                range.clone(),
                inline_style(false, true, false, false),
            ));
        }
        for range in &self.decorations.strike {
            decorations.push(TextDecoration::new(
                range.clone(),
                inline_style(false, false, true, false),
            ));
        }
        for range in &self.decorations.link {
            decorations.push(TextDecoration::new(
                range.clone(),
                inline_style(false, false, false, true),
            ));
        }
        self.styles.set(decorations, cx);
    }
}

// Hàm `inline_style` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `inline_style` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn inline_style(bold: bool, italic: bool, strike: bool, link: bool) -> HighlightStyle {
    HighlightStyle {
        font_weight: bold.then_some(FontWeight::BOLD),
        font_style: italic.then_some(FontStyle::Italic),
        strikethrough: strike.then_some(StrikethroughStyle {
            thickness: px(1.),
            color: None,
        }),
        underline: link.then_some(UnderlineStyle {
            thickness: px(1.),
            color: None,
            wavy: false,
        }),
        ..Default::default()
    }
}

/// Hàm `inlay_at` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `inlay_at` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub(crate) fn inlay_at(text: &str, offset: usize, label: &str) -> InlayHint {
    let offset = crate::rte_model::floor_char_boundary(text, offset.min(text.len()));
    let before = &text[..offset];
    let line = before.bytes().filter(|&b| b == b'\n').count() as u32;
    let start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let character = text[start..offset].encode_utf16().count() as u32;
    InlayHint {
        position: Position { line, character },
        label: InlayHintLabel::String(label.to_string()),
        kind: Some(InlayHintKind::TYPE),
        text_edits: None,
        tooltip: None,
        padding_left: None,
        padding_right: None,
        data: None,
    }
}

// Khối `impl` liên kết hành vi của `EventEmitter` với các trait hoặc method được khai báo bên trong.
impl EventEmitter<RichTextEditorEvent> for RichTextEditor {}

// Khối `impl` liên kết hành vi của `RichTextEditor` với các trait hoặc method được khai báo bên trong.
impl Render for RichTextEditor {
    // Hàm `render` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `render` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_toolbar(cx);
        let instance = self.instance_id;
        let prefix = self.prefix;
        let count = char_len(&self.editor.read(cx).value());
        let state = self.toolbar;
        // tracing::info!(
        //     target: "components::rte",
        //     marker = "rte_render",
        //     instance_id = instance,
        //     prefix,
        //     current_font_size = self.font_size,
        //     toolbar_font_size = state.font_size,
        //     "RichTextEditor render after state update"
        // );
        // tracing::info!(
        //     target: "components::rte",
        //     marker = "editor_wrapper_text_size",
        //     instance_id = instance,
        //     editor_entity = ?self.editor,
        //     text_size_px = self.font_size as f32,
        //     "RTE wrapper supplies text_size directly to Editor"
        // );
        // tracing::info!(
        //     target: "components::rte",
        //     marker = "editor_text_style_source",
        //     instance_id = instance,
        //     wrapper_text_size = true,
        //     editor_local_text_size_builder = false,
        //     ancestor_override_inspectable = false,
        //     "RTE supplies wrapper text_size; Editor has no local text-size builder in this code path"
        // );
        let cap = self.char_cap;
        let this = cx.weak_entity();
        let on_command = Rc::new(move |command: RteCommand, _: &mut Window, cx: &mut App| {
            let _ = this.update(cx, |rte, cx| rte.apply_command(command, cx));
        });

        v_flex()
            .id((id_suffix(prefix, "root"), instance))
            .test_support()
            .w_full()
            .min_h_0()
            .gap_1()
            .child(toolbar(prefix, instance, state, on_command))
            .child(
                div()
                    .id((id_suffix(prefix, "editor"), instance))
                    .relative()
                    .test_support()
                    .w_full()
                    .min_h_16()
                    .max_h_40()
                    .child(
                        div()
                            .font_family("Ink Free")
                            // .text_size(px(self.font_size as f32))
                            .text_size(px(72.))
                            .child(
                                Editor::new(&self.editor)
                                    .h(rems(10.))
                                    .aria_label(self.placeholder.clone())
                                    .gutter_style(GutterStyle::default().with_gap(rems(0.))),
                            ),
                    )
                    .when_some(cap, |el, max| {
                        el.child(
                            div()
                                .id((id_suffix(prefix, "count"), instance))
                                .absolute()
                                .bottom_1()
                                .right_2()
                                .w_full()
                                .test_support()
                                .child(
                                    Label::new(format!("{count}/{max}"))
                                        .text_right()
                                        .text_sm()
                                        .text_color(cx.theme().muted_foreground),
                                ),
                        )
                    }),
            )
    }
}

// Hàm `id_suffix` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `id_suffix` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn id_suffix(prefix: &'static str, suffix: &'static str) -> &'static str {
    match (prefix, suffix) {
        ("ocr-note", "root") => "ocr-note-root",
        ("ocr-note", "count") => "ocr-note-count",
        ("ocr-note", "editor") => "ocr-note-editor",
        ("ocr-note", "toolbar") => "ocr-note-toolbar",
        ("ocr-note", "bold") => "ocr-note-bold",
        ("ocr-note", "italic") => "ocr-note-italic",
        ("ocr-note", "font-size") => "ocr-note-font-size",
        ("ocr-note", "font-size-dd") => "ocr-note-font-size-dd",
        ("ocr-note", "font-size-button") => "ocr-note-font-size-button",
        ("ocr-note", "ul") => "ocr-note-ul",
        ("ocr-note", "ol") => "ocr-note-ol",
        ("ocr-note", "link") => "ocr-note-link",
        ("ocr-note", "strike") => "ocr-note-strike",
        ("ocr-note", "indent") => "ocr-note-indent",
        ("ocr-note", "clear") => "ocr-note-clear",
        ("rte", "count") => "rte-count",
        ("rte", "editor") => "rte-editor",
        ("rte", "toolbar") => "rte-toolbar",
        ("rte", "bold") => "rte-bold",
        ("rte", "italic") => "rte-italic",
        ("rte", "font-size") => "rte-font-size",
        ("rte", "font-size-dd") => "rte-font-size-dd",
        ("rte", "font-size-button") => "rte-font-size-button",
        ("rte", "ul") => "rte-ul",
        ("rte", "ol") => "rte-ol",
        ("rte", "link") => "rte-link",
        ("rte", "strike") => "rte-strike",
        ("rte", "indent") => "rte-indent",
        ("rte", "clear") => "rte-clear",
        _ => prefix,
    }
}

// Kiểu `ToolbarState` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `ToolbarState` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy)]
struct ToolbarState {
    bold: bool,
    italic: bool,
    strike: bool,
    link: bool,
    link_disabled: bool,
    ul: bool,
    ol: bool,
    indent: bool,
    font_size: u8,
}

// Khối `impl` liên kết hành vi của `ToolbarState` với các trait hoặc method được khai báo bên trong.
impl Default for ToolbarState {
    // Hàm `default` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn default() -> Self {
        Self {
            bold: false,
            italic: false,
            strike: false,
            link: false,
            link_disabled: true,
            ul: false,
            ol: false,
            indent: false,
            font_size: 14,
        }
    }
}

// Hàm `toolbar` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `toolbar` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn toolbar(
    prefix: &'static str,
    id: u64,
    state: ToolbarState,
    on_command: RteOnCommand,
) -> impl IntoElement {
    let font_size = state.font_size;
    h_flex()
        .id((id_suffix(prefix, "toolbar"), id))
        .test_support()
        .gap_1()
        .flex_wrap()
        .child(cmd_toggle(
            (id_suffix(prefix, "bold"), id),
            "In Đậm",
            IconName::Bold.solid(),
            RteCommand::Bold,
            state.bold,
            on_command.clone(),
        ))
        .child(cmd_toggle(
            (id_suffix(prefix, "italic"), id),
            "In Nghiêng",
            IconName::Italic.solid(),
            RteCommand::Italic,
            state.italic,
            on_command.clone(),
        ))
        .child(
            div()
                .id((id_suffix(prefix, "font-size"), id))
                .test_support()
                .child(
                    DropdownButton::new((id_suffix(prefix, "font-size-dd"), id))
                        .disabled(true)
                        .button(
                            Button::new((id_suffix(prefix, "font-size-button"), id))
                                .ghost()
                                .label(format!("{font_size}px"))
                                .tooltip("Cỡ chữ")
                                .on_click({
                                    let on_command = on_command.clone();
                                    move |_, window, cx| {
                                        on_command(RteCommand::FontSize(font_size), window, cx)
                                    }
                                }),
                        )
                        .dropdown_menu({
                            let on_command = on_command.clone();
                            move |menu, _, _| {
                                FONT_SIZES.iter().copied().fold(menu, |menu, size| {
                                    let on_command = on_command.clone();
                                    menu.item(
                                        PopupMenuItem::new(format!("{size}px"))
                                            .checked(size == font_size)
                                            .on_click(move |_, window, cx| {
                                                on_command(RteCommand::FontSize(size), window, cx)
                                            }),
                                    )
                                })
                            }
                        }),
                ),
        )
        .children(
            [
                (
                    "ul",
                    "Danh sách",
                    IconName::ListBullet,
                    RteCommand::BulletList,
                    state.ul,
                    false,
                ),
                (
                    "ol",
                    "Danh sách số",
                    IconName::NumberedList,
                    RteCommand::OrderedList,
                    state.ol,
                    false,
                ),
                (
                    "link",
                    "Liên kết",
                    IconName::Link,
                    RteCommand::Link,
                    state.link,
                    state.link_disabled,
                ),
                (
                    "strike",
                    "Gạch ngang",
                    IconName::Strikethrough,
                    RteCommand::Strikethrough,
                    state.strike,
                    false,
                ),
                (
                    "indent",
                    "Thụt list",
                    IconName::ArrowRight,
                    RteCommand::IndentList,
                    state.indent,
                    false,
                ),
                (
                    "clear",
                    "Xóa định dạng",
                    IconName::ArchiveBoxXMark,
                    RteCommand::ClearFormatting,
                    false,
                    false,
                ),
            ]
            .into_iter()
            .map(|(key, tooltip, icon, command, selected, disabled)| {
                let on_command = on_command.clone();
                IconButton::new((id_suffix(prefix, key), id))
                    .ghost()
                    .icon(Icon::new(icon.solid()))
                    .tooltip(tooltip)
                    .selected(selected)
                    .toggled(selected)
                    .disabled(disabled)
                    .on_click(move |_, window, cx| on_command(command, window, cx))
            }),
        )
}

// Hàm `cmd_toggle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cmd_toggle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn cmd_toggle(
    id: impl Into<ElementId>,
    tooltip: &'static str,
    icon: AppIcon,
    command: RteCommand,
    checked: bool,
    on_command: RteOnCommand,
) -> impl IntoElement {
    Toggle::new(id)
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(tooltip)
        .checked(checked)
        .on_click(move |_, window, cx| on_command(command, window, cx))
}

// Module `unicode_offset_tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod unicode_offset_tests {
    use super::inlay_at;

    // Hàm `inlay_at_utf16_column_not_utf8_bytes_for_vietnamese` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `inlay_at_utf16_column_not_utf8_bytes_for_vietnamese` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn inlay_at_utf16_column_not_utf8_bytes_for_vietnamese() {
        let text = "ễx";
        assert_eq!(text.len(), 4);
        let hint = inlay_at(text, 3, "• ");
        assert_eq!(hint.position.line, 0);
        assert_eq!(hint.position.character, 1);
        let inside = inlay_at(text, 1, "• ");
        assert_eq!(inside.position.character, 0);
        let emoji = "😀a";
        assert_eq!(emoji.len(), 5);
        let after = inlay_at(emoji, 4, "• ");
        assert_eq!(after.position.character, 2);
        let line = "a\nễ";
        let at = inlay_at(line, line.len(), "1. ");
        assert_eq!(at.position.line, 1);
        assert_eq!(at.position.character, 1);
    }
}
