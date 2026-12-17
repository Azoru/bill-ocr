use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

use app_assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _,
    Icon,
    attachment::{Attachment, AttachmentContent, AttachmentMedia, AttachmentTitle},
    button::{Button, ButtonVariants},
    carousel::{
        Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPrevious,
        CarouselState,
    },
    h_flex,
    input::{
        EditorState, InputEditsEvent, InputEvent, InlayHintProvider, LineDecoration,
        LineDecorationCollection, LineDecorationProvider, Rope, TextDecoration,
        TextDecorationCollection,
    },
    label::Label,
    scroll::ScrollableElement as _,
    shimmer::ShimmerText,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use lsp_types::{InlayHint, InlayHintKind, InlayHintLabel, Position};

use crate::commands::{open_bill, session_shows_carousel};
use crate::model::{Bill, BillId, BillWorkspace};
use crate::note::{
    ListKind, NOTE_MAX_CHARS, NoteCommand, NoteDecorations, StickyStyle, note_char_len,
};
use crate::note_editor::NoteEditorProps;

pub struct BillView {
    workspace: BillWorkspace,
    selected_bill_id: Option<BillId>,
    carousel: Entity<CarouselState>,
    _carousel_sub: Subscription,
    pub(crate) note_editor: Entity<EditorState>,
    note_styles: TextDecorationCollection,
    _note_lines: LineDecorationCollection,
    _note_change: Subscription,
    _note_edits: Subscription,
    sticky: StickyStyle,
    applying: bool,
    note_reload: bool,
}

struct NoteInlays(WeakEntity<BillView>);

impl InlayHintProvider for NoteInlays {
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

struct NoteLines(WeakEntity<BillView>);

impl LineDecorationProvider for NoteLines {
    fn line_decorations(&self, rows: Range<usize>, cx: &App) -> Vec<LineDecoration> {
        let Some(view) = self.0.upgrade() else {
            return Vec::new();
        };
        let view = view.read(cx);
        let Some(bill) = view.selected_bill() else {
            return Vec::new();
        };
        let text = bill.note();
        let muted = cx.theme().muted_foreground.opacity(0.2);
        let mut out = Vec::new();
        for block in &bill.note_decorations().blocks {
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

impl BillView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let carousel = cx.new(|_| CarouselState::new(0));
        let _carousel_sub = cx.subscribe(&carousel, |this, _, event: &CarouselEvent, cx| {
            let CarouselEvent::Change(index) = event;
            this.select_bill_at(*index, cx);
        });
        let view = cx.weak_entity();
        let note_editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .searchable(false)
                .placeholder("Ghi chú")
        });
        let note_styles = note_editor.update(cx, |state, cx| {
            state.create_decorations_collection(Vec::new(), cx)
        });
        let _note_lines = note_editor.update(cx, |state, cx| {
            state.create_line_decorations_collection(Rc::new(NoteLines(view.clone())), cx)
        });
        note_editor.update(cx, |state, _| {
            state.lsp_mut().inlay_hint_provider = Some(Rc::new(NoteInlays(view)));
        });
        let _note_change = cx.subscribe(&note_editor, |this, editor, event: &InputEvent, cx| {
            if this.applying {
                return;
            }
            if matches!(event, InputEvent::Change) {
                this.sync_note_from_editor(&editor, cx);
            }
        });
        let _note_edits =
            cx.subscribe(&note_editor, |this, editor, event: &InputEditsEvent, cx| {
                if this.applying {
                    return;
                }
                this.apply_edits(event, &editor, cx);
            });
        Self {
            workspace: BillWorkspace::new(),
            selected_bill_id: None,
            carousel,
            _carousel_sub,
            note_editor,
            note_styles,
            _note_lines,
            _note_change,
            _note_edits,
            sticky: StickyStyle::default(),
            applying: false,
            note_reload: false,
        }
    }

    pub fn workspace(&self) -> &BillWorkspace {
        &self.workspace
    }

    pub fn workspace_mut(&mut self) -> &mut BillWorkspace {
        &mut self.workspace
    }

    pub fn selected_bill_id(&self) -> Option<BillId> {
        self.selected_bill_id
    }

    pub fn selected_bill(&self) -> Option<&Bill> {
        let id = self.selected_bill_id?;
        self.workspace.current_session().bill(id)
    }

    pub fn note_editor(&self) -> &Entity<EditorState> {
        &self.note_editor
    }

    pub fn sticky(&self) -> StickyStyle {
        self.sticky
    }

    pub fn pull_editor_for_test(&mut self, cx: &mut Context<Self>) {
        let editor = self.note_editor.clone();
        self.sync_note_from_editor(&editor, cx);
    }

    pub fn select_bill_for_test(&mut self, id: BillId, cx: &mut Context<Self>) {
        self.flush_note_to_bill(cx);
        self.selected_bill_id = Some(id);
        self.sticky = StickyStyle::default();
        self.note_reload = true;
        self.sync_carousel(cx);
        cx.notify();
    }

    fn prefix_hints(&self, text: &str) -> Vec<InlayHint> {
        let Some(bill) = self.selected_bill() else {
            return Vec::new();
        };
        let d = bill.note_decorations();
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

    pub fn open_paths(&mut self, paths: impl IntoIterator<Item = PathBuf>, cx: &mut Context<Self>) {
        self.flush_note_to_bill(cx);
        for path in paths {
            let Some(text) = path.to_str() else {
                continue;
            };
            if let Some(id) = open_bill(&mut self.workspace, text) {
                self.selected_bill_id = Some(id);
            }
        }
        self.sync_carousel(cx);
        self.note_reload = true;
        cx.notify();
    }

    pub fn complete_selected_mock_ocr(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.selected_bill_id else {
            return false;
        };
        let Some(bill) = self.workspace.current_session_mut().bill_mut(id) else {
            return false;
        };
        let ok = ocr::complete_loaded(
            bill.ocr_mut(),
            ocr::OcrResult {
                text: "mock".into(),
            },
        )
        .is_ok();
        if ok {
            cx.notify();
        }
        ok
    }

    pub fn fail_selected_mock_ocr(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.selected_bill_id else {
            return false;
        };
        let Some(bill) = self.workspace.current_session_mut().bill_mut(id) else {
            return false;
        };
        let ok = ocr::fail(bill.ocr_mut(), "mock").is_ok();
        if ok {
            cx.notify();
        }
        ok
    }

    pub fn prompt_open_images(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(SharedString::from("Mở ảnh")),
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.await else {
                tracing::warn!("image picker response channel closed");
                return;
            };
            let paths = match result {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(_) => {
                    tracing::warn!("image picker failed");
                    return;
                }
            };
            this.update(cx, |this, cx| {
                this.open_paths(paths, cx);
            })
            .ok();
        })
        .detach();
    }

    fn select_bill_at(&mut self, index: usize, cx: &mut Context<Self>) {
        self.flush_note_to_bill(cx);
        self.selected_bill_id = self
            .workspace
            .current_session()
            .bills()
            .get(index)
            .map(Bill::id);
        self.sticky = StickyStyle::default();
        self.note_reload = true;
        cx.notify();
    }

    fn sync_carousel(&mut self, cx: &mut Context<Self>) {
        let n = self.workspace.current_session().len();
        let selected = self.selected_bill_id.and_then(|id| {
            self.workspace
                .current_session()
                .bills()
                .iter()
                .position(|bill| bill.id() == id)
        });
        self.carousel.update(cx, |state, cx| {
            state.set_item_count(n, cx);
            if let Some(index) = selected {
                state.set_selected_index(index, cx);
            }
        });
    }

    fn ensure_selected_bill(&mut self) -> BillId {
        if let Some(id) = self.selected_bill_id {
            if self.workspace.current_session().bill(id).is_some() {
                return id;
            }
        }
        let session = self.workspace.current_session();
        if let Some(id) = session.bills().first().map(Bill::id) {
            self.selected_bill_id = Some(id);
            return id;
        }
        let id = self.workspace.current_session_mut().add_bill();
        self.selected_bill_id = Some(id);
        id
    }

    fn flush_note_to_bill(&mut self, cx: &mut App) {
        let text = self.note_editor.read(cx).value().to_string();
        let id = match self.selected_bill_id {
            Some(id) => id,
            None => return,
        };
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            bill.set_note(text);
        }
    }

    fn sync_note_from_editor(&mut self, editor: &Entity<EditorState>, cx: &mut Context<Self>) {
        let mut text = editor.read(cx).value().to_string();
        if note_char_len(&text) > NOTE_MAX_CHARS {
            text = crate::note::clamp_note(&text);
            let clamped = text.clone();
            let editor = editor.clone();
            self.applying = true;
            cx.spawn(async move |this, cx| {
                this.update_in(cx, |this, window, cx| {
                    editor.update(cx, |state, cx| {
                        state.set_value(clamped, window, cx);
                    });
                    this.applying = false;
                    this.paint_decorations(cx);
                })
                .ok();
            })
            .detach();
        }
        let id = self.ensure_selected_bill();
        let sticky = self.sticky;
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            let old_len = bill.note().len();
            bill.set_note(&text);
            let new_len = bill.note().len();
            if new_len > old_len {
                bill.note_decorations_mut()
                    .apply_sticky(old_len..new_len, sticky);
            }
        }
        self.paint_decorations(cx);
        cx.notify();
    }

    fn apply_edits(
        &mut self,
        event: &InputEditsEvent,
        editor: &Entity<EditorState>,
        cx: &mut Context<Self>,
    ) {
        let id = self.ensure_selected_bill();
        let sticky = self.sticky;
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            for (edit, after) in event.edits() {
                let range = edit.start_byte..edit.old_end_byte;
                let new_len = edit.new_end_byte - edit.start_byte;
                bill.note_decorations_mut().adjust_edit(range, new_len);
                if new_len > 0 {
                    bill.note_decorations_mut()
                        .apply_sticky(edit.start_byte..edit.new_end_byte, sticky);
                }
                bill.set_note(after.to_string());
            }
        }
        let _ = editor;
        self.paint_decorations(cx);
        cx.notify();
    }

    pub fn insert_note_text(&mut self, chunk: &str, cx: &mut Context<Self>) -> bool {
        let id = self.ensure_selected_bill();
        let ok = self
            .workspace
            .current_session_mut()
            .bill_mut(id)
            .map(|bill| {
                let at = bill.note().len();
                bill.insert_note(at, chunk)
            })
            .unwrap_or(false);
        if ok {
            self.note_reload = true;
        }
        cx.notify();
        ok
    }

    pub fn apply_note_command(
        &mut self,
        command: NoteCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.ensure_selected_bill();
        let range = self.note_editor.read(cx).selected_range();
        let empty = range.is_empty();
        if matches!(
            command,
            NoteCommand::Bold | NoteCommand::Italic | NoteCommand::Strikethrough
        ) && empty
        {
            match command {
                NoteCommand::Bold => self.sticky.bold = !self.sticky.bold,
                NoteCommand::Italic => self.sticky.italic = !self.sticky.italic,
                NoteCommand::Strikethrough => self.sticky.strike = !self.sticky.strike,
                _ => {}
            }
            cx.notify();
            return;
        }
        if matches!(command, NoteCommand::Link) && empty {
            return;
        }
        let text = self.note_editor.read(cx).value().to_string();
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            if bill.note() != text {
                bill.set_note(&text);
            }
            let d = bill.note_decorations_mut();
            match command {
                NoteCommand::Bold
                | NoteCommand::Italic
                | NoteCommand::Strikethrough
                | NoteCommand::Link => d.toggle_inline(range, command),
                NoteCommand::Heading(level) => d.toggle_heading(&text, range, level),
                NoteCommand::BulletList => d.toggle_list(&text, range, ListKind::Bullet),
                NoteCommand::OrderedList => d.toggle_list(&text, range, ListKind::Numbered),
                NoteCommand::IndentList => d.toggle_indent(&text, range),
                NoteCommand::ClearFormatting => {
                    d.clear_range(range);
                    self.sticky = StickyStyle::default();
                }
            }
        }
        let _ = window;
        self.paint_decorations(cx);
        self.note_editor.update(cx, |state, cx| state.refresh(cx));
        cx.notify();
    }

    pub fn set_note_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        let id = self.ensure_selected_bill();
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            bill.set_note(text);
            bill.set_note_decorations(NoteDecorations::default());
        }
        self.note_reload = true;
        cx.notify();
    }

    fn push_editor_value(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.applying = true;
        self.note_editor.update(cx, |state, cx| {
            state.set_value(text, window, cx);
        });
        self.applying = false;
    }

    fn paint_decorations(&mut self, cx: &mut App) {
        let Some(bill) = self.selected_bill() else {
            self.note_styles.clear(cx);
            return;
        };
        let mut decorations = Vec::new();
        for mark in &bill.note_decorations().inline {
            decorations.push(TextDecoration::new(
                mark.range.clone(),
                inline_style(mark.bold, mark.italic, mark.strike, mark.link),
            ));
        }
        for block in &bill.note_decorations().blocks {
            if let Some(level) = block.heading {
                decorations.push(TextDecoration::new(
                    block.range.clone(),
                    heading_style(level),
                ));
            }
        }
        self.note_styles.set(decorations, cx);
    }

    pub fn load_selected_into_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self
            .selected_bill()
            .map(|b| b.note().to_string())
            .unwrap_or_default();
        self.push_editor_value(&value, window, cx);
        self.paint_decorations(cx);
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

fn bill_image(id: u64, path: &str) -> impl IntoElement {
    div()
        .id(("ocr-image", id))
        .test_support()
        .w_full()
        .min_h_32()
        .flex()
        .items_center()
        .justify_center()
        .child(
            img(PathBuf::from(path))
                .id(("ocr-image-src", id))
                .w_full()
                .object_fit(ObjectFit::Contain),
        )
}

impl Render for BillView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.note_reload {
            self.note_reload = false;
            let value = self
                .selected_bill()
                .map(|b| b.note().to_string())
                .unwrap_or_default();
            self.push_editor_value(&value, window, cx);
            self.paint_decorations(cx);
        }
        let slides: Vec<(u64, String)> = self
            .workspace
            .current_session()
            .bills()
            .iter()
            .filter_map(|bill| bill.path().map(|path| (bill.id().raw(), path.to_string())))
            .collect();
        let show_carousel = session_shows_carousel(slides.len());
        let loading = self
            .selected_bill()
            .map(|bill| bill.ocr().is_loading())
            .unwrap_or(false);
        let selected = self
            .selected_bill()
            .and_then(|bill| bill.path().map(|path| (bill.id().raw(), path.to_string())));
        let note_bill_id = self.selected_bill().map(|bill| bill.id().raw()).unwrap_or(0);
        let note_count = self
            .selected_bill()
            .map(|bill| note_char_len(bill.note()))
            .unwrap_or(0);
        let this = cx.weak_entity();

        v_flex()
            .id("ocr-image-ui")
            .test_support()
            .size_full()
            .gap_2()
            .min_h_0()
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("open-image-dialog")
                            .primary()
                            .label("Mở ảnh")
                            .on_click({
                                let this = this.clone();
                                move |_, _, cx| {
                                    let _ = this.update(cx, |view, cx| {
                                        view.prompt_open_images(cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        div().id("ocr-attachment").test_support().child(
                            Attachment::new()
                                .id("ocr-attachment-card")
                                .media(
                                    AttachmentMedia::new()
                                        .child(Icon::new(IconName::Plus.solid())),
                                )
                                .content(
                                    AttachmentContent::new().title(AttachmentTitle::new("Thêm ảnh")),
                                )
                                .on_click({
                                    let this = this.clone();
                                    move |_, _, cx| {
                                        let _ = this.update(cx, |view, cx| {
                                            view.prompt_open_images(cx);
                                        });
                                    }
                                }),
                        ),
                    ),
            )
            .child(
                div()
                    .id("ocr-image-scroll")
                    .test_support()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scrollbar()
                    .map(|el| {
                        let el = if show_carousel {
                            el.child(
                                div().id("ocr-carousel").test_support().w_full().child(
                                    Carousel::new("ocr-carousel-root", &self.carousel)
                                        .accessibility_label("Hóa đơn trong phiên")
                                        .w_full()
                                        .child(CarouselContent::new(&self.carousel).children(
                                            slides.iter().enumerate().map(|(index, (id, path))| {
                                                let name = std::path::Path::new(path)
                                                    .file_name()
                                                    .and_then(|n| n.to_str())
                                                    .unwrap_or(path);
                                                CarouselItem::new(
                                                    ("ocr-carousel-item", *id),
                                                    index,
                                                    &self.carousel,
                                                )
                                                .child(Label::new(name.to_string()))
                                            }),
                                        ))
                                        .child(CarouselPrevious::new(&self.carousel))
                                        .child(CarouselNext::new(&self.carousel)),
                                ),
                            )
                        } else {
                            el
                        };
                        if let Some((id, path)) = selected {
                            el.child(bill_image(id, &path))
                        } else {
                            el.child(Label::new("Chưa có ảnh"))
                        }
                    }),
            )
            .when(loading, |el| {
                el.child(
                    div()
                        .id("ocr-shimmer")
                        .test_support()
                        .child(ShimmerText::new("Đang OCR…").id("ocr-shimmer-text")),
                )
            })
            .child(NoteEditorProps {
                bill_id: note_bill_id,
                count: note_count,
                editor: self.note_editor.clone(),
                on_command: Box::new({
                    let this = this.clone();
                    move |command, window, cx| {
                        let _ = this.update(cx, |view, cx| {
                            view.apply_note_command(command, window, cx);
                        });
                    }
                }),
            })
    }
}
