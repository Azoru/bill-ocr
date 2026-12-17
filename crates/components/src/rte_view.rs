use std::ops::Range;
use std::rc::Rc;

use app_assets::{AppIcon, IconName};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _,
    Icon,
    button::{Button, ButtonVariants as _, DropdownButton, Toggle, ToggleVariants as _},
    h_flex,
    input::{
        Editor, EditorState, GutterStyle, InputEditsEvent, InputEvent, InlayHintProvider,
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
    ListKind, RteCommand, RteDecorations, StickyStyle, char_len, clamp_chars,
};

pub enum RichTextEditorEvent {
    Change,
}

pub struct RichTextEditor {
    editor: Entity<EditorState>,
    styles: TextDecorationCollection,
    _lines: LineDecorationCollection,
    _change: Subscription,
    _edits: Subscription,
    decorations: RteDecorations,
    sticky: StickyStyle,
    applying: bool,
    last_len: usize,
    committed: String,
    char_cap: Option<usize>,
    prefix: &'static str,
    instance_id: u64,
    placeholder: SharedString,
}

struct RteInlays(WeakEntity<RichTextEditor>);

impl InlayHintProvider for RteInlays {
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

struct RteLines(WeakEntity<RichTextEditor>);

impl LineDecorationProvider for RteLines {
    fn line_decorations(&self, rows: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        let Some(view) = self.0.upgrade() else {
            return Vec::new();
        };
        let view = view.read(cx);
        let text = view.editor.read(cx).value();
        let text = text.as_ref();
        let muted = cx.theme().muted_foreground.opacity(0.2);
        let mut out = Vec::new();
        for block in &view.decorations.blocks {
            if !block.indent {
                continue;
            }
            let row = text[..block.range.start.min(text.len())]
                .bytes()
                .filter(|&b| b == b'\n')
                .count();
            if rows.contains(&row) {
                out.push(LineDecoration::new(row).with_background(muted));
            }
        }
        out
    }
}

impl RichTextEditor {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let view = cx.weak_entity();
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .searchable(false)
                .placeholder("Ghi chú")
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
        Self {
            editor,
            styles,
            _lines,
            _change,
            _edits,
            decorations: RteDecorations::default(),
            sticky: StickyStyle::default(),
            applying: false,
            last_len: 0,
            committed: String::new(),
            char_cap: None,
            prefix: "rte",
            instance_id: 0,
            placeholder: SharedString::from("Ghi chú"),
        }
    }

    pub fn editor(&self) -> &Entity<EditorState> {
        &self.editor
    }

    pub fn sticky(&self) -> StickyStyle {
        self.sticky
    }

    pub fn decorations(&self) -> &RteDecorations {
        &self.decorations
    }

    pub fn text(&self, cx: &App) -> String {
        self.editor.read(cx).value().to_string()
    }

    pub fn char_cap(&self) -> Option<usize> {
        self.char_cap
    }

    pub fn set_char_cap(&mut self, max: Option<usize>, cx: &mut Context<Self>) {
        self.char_cap = max;
        cx.notify();
    }

    pub fn set_id_prefix(&mut self, prefix: &'static str, cx: &mut Context<Self>) {
        self.prefix = prefix;
        cx.notify();
    }

    pub fn set_instance_id(&mut self, id: u64, cx: &mut Context<Self>) {
        self.instance_id = id;
        cx.notify();
    }

    pub fn set_placeholder(&mut self, placeholder: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.placeholder = placeholder.into();
        cx.notify();
    }

    pub fn load(
        &mut self,
        text: impl Into<String>,
        decorations: RteDecorations,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = clamp_chars(&text.into(), self.char_cap);
        self.decorations = decorations;
        self.sticky = StickyStyle::default();
        self.push_value(&text, window, cx);
        self.last_len = text.len();
        self.committed = text;
        self.paint_decorations(cx);
        cx.notify();
    }

    pub fn pull_for_test(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.last_len = 0;
        let editor = self.editor.clone();
        self.sync_from_editor(&editor, cx);
        if let Some(max) = self.char_cap {
            let text = editor.read(cx).value().to_string();
            if char_len(&text) > max {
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
    }

    pub fn apply_command(&mut self, command: RteCommand, cx: &mut Context<Self>) {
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
            cx.notify();
            return;
        }
        if matches!(command, RteCommand::Link) && empty {
            return;
        }
        let text = self.editor.read(cx).value().to_string();
        match command {
            RteCommand::Bold | RteCommand::Italic | RteCommand::Strikethrough | RteCommand::Link => {
                self.decorations.toggle_inline(range, command)
            }
            RteCommand::Heading(level) => self.decorations.toggle_heading(&text, range, level),
            RteCommand::BulletList => self.decorations.toggle_list(&text, range, ListKind::Bullet),
            RteCommand::OrderedList => {
                self.decorations.toggle_list(&text, range, ListKind::Numbered)
            }
            RteCommand::IndentList => self.decorations.toggle_indent(&text, range),
            RteCommand::ClearFormatting => {
                self.decorations.clear_range(range);
                self.sticky = StickyStyle::default();
            }
        }
        self.paint_decorations(cx);
        self.editor.update(cx, |state, cx| state.refresh(cx));
        cx.emit(RichTextEditorEvent::Change);
        cx.notify();
    }

    fn prefix_hints(&self, text: &str) -> Vec<InlayHint> {
        let d = &self.decorations;
        let mut hints = Vec::new();
        for range in d.bullet_ranges() {
            hints.push(inlay_at(text, range.start, "• "));
        }
        for (range, label) in d.numbered_labels(text) {
            hints.push(inlay_at(text, range.start, &format!("{label} ")));
        }
        for block in &d.blocks {
            if block.indent {
                hints.push(inlay_at(text, block.range.start, "    "));
            }
        }
        hints
    }

    fn push_value(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.applying = true;
        self.editor.update(cx, |state, cx| {
            state.set_value(text, window, cx);
        });
        self.applying = false;
    }

    fn sync_from_editor(&mut self, editor: &Entity<EditorState>, cx: &mut Context<Self>) {
        let mut text = editor.read(cx).value().to_string();
        if let Some(max) = self.char_cap {
            if char_len(&text) > max {
                text = if char_len(&self.committed) >= max {
                    self.committed.clone()
                } else {
                    clamp_chars(&text, Some(max))
                };
                let clamped = text.clone();
                let editor = editor.clone();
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
        }
        let new_len = text.len();
        if new_len > self.last_len {
            self.decorations
                .apply_sticky(self.last_len..new_len, self.sticky);
        }
        self.last_len = new_len.min(text.len());
        if self.char_cap.is_none_or(|max| char_len(&text) <= max) {
            self.committed = text;
        }
        cx.emit(RichTextEditorEvent::Change);
        self.paint_decorations(cx);
        cx.notify();
    }

    fn apply_edits(
        &mut self,
        event: &InputEditsEvent,
        editor: &Entity<EditorState>,
        cx: &mut Context<Self>,
    ) {
        let sticky = self.sticky;
        for (edit, _after) in event.edits() {
            let range = edit.start_byte..edit.old_end_byte;
            let new_len = edit.new_end_byte - edit.start_byte;
            self.decorations.adjust_edit(range, new_len);
            if new_len > 0 {
                self.decorations
                    .apply_sticky(edit.start_byte..edit.new_end_byte, sticky);
            }
        }
        if let Some(max) = self.char_cap {
            let text = editor.read(cx).value().to_string();
            if char_len(&text) > max {
                let clamped = if char_len(&self.committed) >= max {
                    self.committed.clone()
                } else {
                    clamp_chars(&text, Some(max))
                };
                let editor = editor.clone();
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
        }
        self.last_len = editor.read(cx).value().len();
        self.paint_decorations(cx);
        cx.emit(RichTextEditorEvent::Change);
        cx.notify();
    }

    fn paint_decorations(&mut self, cx: &mut App) {
        let mut decorations = Vec::new();
        for mark in &self.decorations.inline {
            decorations.push(TextDecoration::new(
                mark.range.clone(),
                inline_style(mark.bold, mark.italic, mark.strike, mark.link),
            ));
        }
        for block in &self.decorations.blocks {
            if let Some(level) = block.heading {
                decorations.push(TextDecoration::new(block.range.clone(), heading_style(level)));
            }
        }
        self.styles.set(decorations, cx);
    }
}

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

fn heading_style(level: u8) -> HighlightStyle {
    let weight = match level {
        1 => FontWeight::BLACK,
        2 => FontWeight::EXTRA_BOLD,
        3 => FontWeight::BOLD,
        4 => FontWeight::SEMIBOLD,
        5 => FontWeight::MEDIUM,
        _ => FontWeight::NORMAL,
    };
    HighlightStyle {
        font_weight: Some(weight),
        ..Default::default()
    }
}

fn inlay_at(text: &str, offset: usize, label: &str) -> InlayHint {
    let offset = offset.min(text.len());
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

impl EventEmitter<RichTextEditorEvent> for RichTextEditor {}

impl Render for RichTextEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let instance = self.instance_id;
        let prefix = self.prefix;
        let count = char_len(&self.editor.read(cx).value());
        let cap = self.char_cap;
        let this = cx.weak_entity();
        let on_command = Rc::new(move |command: RteCommand, _: &mut Window, cx: &mut App| {
            let _ = this.update(cx, |rte, cx| rte.apply_command(command, cx));
        });

        v_flex()
            .id((prefix, instance))
            .test_support()
            .w_full()
            .min_h_0()
            .gap_1()
            .child(toolbar(&prefix, instance, on_command))
            .when_some(cap, |el, max| {
                el.child(
                    div()
                        .id((id_suffix(prefix, "count"), instance))
                        .test_support()
                        .child(Label::new(format!("{count}/{max}"))),
                )
            })
            .child(
                div()
                    .id((id_suffix(prefix, "editor"), instance))
                    .test_support()
                    .w_full()
                    .min_h_16()
                    .max_h_40()
                    .child(
                        Editor::new(&self.editor)
                            .h(rems(10.))
                            .aria_label(self.placeholder.clone())
                            .gutter_style(GutterStyle::default().with_gap(rems(0.))),
                    ),
            )
    }
}

fn id_suffix(prefix: &'static str, suffix: &'static str) -> &'static str {
    match (prefix, suffix) {
        ("ocr-note", "count") => "ocr-note-count",
        ("ocr-note", "editor") => "ocr-note-editor",
        ("ocr-note", "toolbar") => "ocr-note-toolbar",
        ("ocr-note", "bold") => "ocr-note-bold",
        ("ocr-note", "italic") => "ocr-note-italic",
        ("ocr-note", "heading") => "ocr-note-heading",
        ("ocr-note", "heading-dd") => "ocr-note-heading-dd",
        ("ocr-note", "heading-h1") => "ocr-note-heading-h1",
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
        ("rte", "heading") => "rte-heading",
        ("rte", "heading-dd") => "rte-heading-dd",
        ("rte", "heading-h1") => "rte-heading-h1",
        ("rte", "ul") => "rte-ul",
        ("rte", "ol") => "rte-ol",
        ("rte", "link") => "rte-link",
        ("rte", "strike") => "rte-strike",
        ("rte", "indent") => "rte-indent",
        ("rte", "clear") => "rte-clear",
        _ => prefix,
    }
}

fn toolbar(
    prefix: &'static str,
    id: u64,
    on_command: Rc<dyn Fn(RteCommand, &mut Window, &mut App) + 'static>,
) -> impl IntoElement {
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
            on_command.clone(),
        ))
        .child(cmd_toggle(
            (id_suffix(prefix, "italic"), id),
            "In Nghiêng",
            IconName::Italic.solid(),
            RteCommand::Italic,
            on_command.clone(),
        ))
        .child(
            div()
                .id((id_suffix(prefix, "heading"), id))
                .test_support()
                .child(
                    DropdownButton::new((id_suffix(prefix, "heading-dd"), id)).button(
                        Button::new((id_suffix(prefix, "heading-h1"), id))
                            .ghost()
                            .label("H1")
                            .tooltip("Tiêu đề")
                            .on_click({
                                let on_command = on_command.clone();
                                move |_, window, cx| on_command(RteCommand::Heading(1), window, cx)
                            }),
                    )
                    .dropdown_menu({
                        let on_command = on_command.clone();
                        move |menu, _, _| {
                            (2u8..=6).fold(menu, |menu, level| {
                                let on_command = on_command.clone();
                                menu.item(PopupMenuItem::new(format!("H{level}")).on_click(
                                    move |_, window, cx| {
                                        on_command(RteCommand::Heading(level), window, cx)
                                    },
                                ))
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
                ),
                (
                    "ol",
                    "Danh sách số",
                    IconName::NumberedList,
                    RteCommand::OrderedList,
                ),
                ("link", "Liên kết", IconName::Link, RteCommand::Link),
                (
                    "strike",
                    "Gạch ngang",
                    IconName::Strikethrough,
                    RteCommand::Strikethrough,
                ),
                (
                    "indent",
                    "Thụt list",
                    IconName::ArrowRight,
                    RteCommand::IndentList,
                ),
                (
                    "clear",
                    "Xóa định dạng",
                    IconName::ArchiveBoxXMark,
                    RteCommand::ClearFormatting,
                ),
            ]
            .into_iter()
            .map(|(key, tooltip, icon, command)| {
                let on_command = on_command.clone();
                IconButton::new((id_suffix(prefix, key), id))
                    .ghost()
                    .icon(Icon::new(icon.solid()))
                    .tooltip(tooltip)
                    .on_click(move |_, window, cx| on_command(command, window, cx))
            }),
        )
}

fn cmd_toggle(
    id: impl Into<ElementId>,
    tooltip: &'static str,
    icon: AppIcon,
    command: RteCommand,
    on_command: Rc<dyn Fn(RteCommand, &mut Window, &mut App) + 'static>,
) -> impl IntoElement {
    Toggle::new(id)
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(tooltip)
        .on_click(move |_, window, cx| on_command(command, window, cx))
}
