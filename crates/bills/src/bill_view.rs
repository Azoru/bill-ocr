use std::path::PathBuf;

use app_assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Icon,
    attachment::{Attachment, AttachmentContent, AttachmentMedia, AttachmentTitle},
    button::{Button, ButtonVariants},
    carousel::{
        Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPrevious,
        CarouselState,
    },
    h_flex,
    label::Label,
    scroll::ScrollableElement as _,
    shimmer::ShimmerText,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::commands::{open_bill, session_shows_carousel};
use crate::model::{Bill, BillId, BillWorkspace};
use crate::note::NoteCommand;
use crate::note_editor::NoteEditorProps;

pub struct BillView {
    workspace: BillWorkspace,
    selected_bill_id: Option<BillId>,
    carousel: Entity<CarouselState>,
    _carousel_sub: Subscription,
    pub(crate) note_focus: FocusHandle,
    pub(crate) note_selection: std::ops::Range<usize>,
    pub(crate) note_selection_reversed: bool,
    pub(crate) note_dragging: bool,
    pub(crate) note_drag_position: Option<Point<Pixels>>,
    pub(crate) note_drag_task: Option<Task<()>>,
    pub(crate) note_marked: Option<std::ops::Range<usize>>,
    pub(crate) note_layout: std::rc::Rc<std::cell::RefCell<Option<TextLayout>>>,
    pub(crate) note_scroll: ScrollHandle,
    pub(crate) note_reveal: bool,
    pub(crate) note_row: Option<usize>,
    pub(crate) note_preferred_x: Option<Pixels>,
}

impl BillView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        crate::note_editor::bind_note_keys(cx);
        let carousel = cx.new(|_| CarouselState::new(0));
        let _carousel_sub = cx.subscribe(&carousel, |this, _, event: &CarouselEvent, cx| {
            let CarouselEvent::Change(index) = event;
            this.select_bill_at(*index, cx);
        });
        Self {
            workspace: BillWorkspace::new(),
            selected_bill_id: None,
            carousel,
            _carousel_sub,
            note_focus: cx.focus_handle(),
            note_selection: 0..0,
            note_selection_reversed: false,
            note_dragging: false,
            note_drag_position: None,
            note_drag_task: None,
            note_marked: None,
            note_layout: Default::default(),
            note_scroll: ScrollHandle::new(),
            note_reveal: false,
            note_row: None,
            note_preferred_x: None,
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

    pub fn open_paths(&mut self, paths: impl IntoIterator<Item = PathBuf>, cx: &mut Context<Self>) {
        for path in paths {
            let Some(text) = path.to_str() else {
                continue;
            };
            if let Some(id) = open_bill(&mut self.workspace, text) {
                self.selected_bill_id = Some(id);
            }
        }
        self.note_selection = 0..0;
        self.note_selection_reversed = false;
        self.note_dragging = false;
        self.note_drag_position = None;
        self.note_drag_task = None;
        self.note_marked = None;
        self.note_reveal = false;
        self.note_row = None;
        self.note_preferred_x = None;
        self.note_scroll.set_offset(point(Pixels::ZERO, Pixels::ZERO));
        self.sync_carousel(cx);
        cx.notify();
    }

    /// Mock OCR loaded (I2). Used by app J2 when the job finishes.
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

    /// Mock OCR failed (I2). Used by app J2 when the job finishes.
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
        self.selected_bill_id = self
            .workspace
            .current_session()
            .bills()
            .get(index)
            .map(Bill::id);
        self.note_selection = 0..0;
        self.note_selection_reversed = false;
        self.note_dragging = false;
        self.note_drag_position = None;
        self.note_drag_task = None;
        self.note_marked = None;
        self.note_reveal = false;
        self.note_row = None;
        self.note_preferred_x = None;
        self.note_scroll.set_offset(point(Pixels::ZERO, Pixels::ZERO));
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
        cx.notify();
        ok
    }

    pub fn apply_note_command(&mut self, command: NoteCommand, cx: &mut Context<Self>) {
        let id = self.ensure_selected_bill();
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            if self.note_selection.is_empty() {
                let note = bill.note();
                let formatted = crate::note::apply_command_on_range(note, 0..note.len(), command);
                if crate::note::note_char_len(&formatted) <= crate::note::NOTE_MAX_CHARS && formatted != note {
                    bill.set_note(formatted);
                    self.note_selection = bill.note().len()..bill.note().len();
                } else { return; }
            } else {
                let note = bill.note();
                let start = self.note_selection.start.min(note.len());
                let end = self.note_selection.end.min(note.len());
                if start <= end && note.is_char_boundary(start) && note.is_char_boundary(end) {
                    let formatted = crate::note::apply_command_on_range(note, start..end, command);
                    if crate::note::note_char_len(&formatted) <= crate::note::NOTE_MAX_CHARS && formatted != note {
                        let cursor = formatted.len() - (note.len() - end);
                        bill.set_note(formatted);
                        self.note_selection = cursor..cursor;
                    } else { return; }
                } else { return; }
            }
            self.note_row = None;
            self.note_preferred_x = None;
            self.note_selection_reversed = false;
            self.note_marked = None;
            self.note_reveal = true;
        }
        cx.notify();
    }

    pub fn set_note_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.note_row = None;
        self.note_preferred_x = None;
        let id = self.ensure_selected_bill();
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            bill.set_note(text);
        }
        cx.notify();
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        let note_bill_id = self
            .selected_bill()
            .map(|bill| bill.id().raw())
            .unwrap_or(0);
        let note_markdown = self
            .selected_bill()
            .map(|bill| SharedString::from(bill.note().to_string()))
            .unwrap_or_else(|| SharedString::from(""));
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
                        div()
                            .id("ocr-attachment")
                            .test_support()
                            .child(
                                Attachment::new()
                                    .id("ocr-attachment-card")
                                    .media(AttachmentMedia::new().child(Icon::new(IconName::Plus.solid())))
                                    .content(
                                        AttachmentContent::new()
                                            .title(AttachmentTitle::new("Thêm ảnh")),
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
                markdown: note_markdown,
                on_command: Box::new({
                    let this = this.clone();
                    move |command, cx| {
                        let _ = this.update(cx, |view, cx| {
                            view.apply_note_command(command, cx);
                        });
                    }
                }),
                input: cx.entity(),
            })
    }
}
