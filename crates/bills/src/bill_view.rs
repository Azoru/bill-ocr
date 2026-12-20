use std::path::{absolute, PathBuf};

use app_assets::IconName;
use components::{RichTextEditor, RichTextEditorEvent};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Icon,
    attachment::{
        Attachment, AttachmentContent, AttachmentGroup, AttachmentMedia, AttachmentTitle,
    },
    carousel::{
        Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPrevious,
        CarouselState,
    },
    h_flex,
    input::EditorState,
    label::Label,
    // scroll::ScrollableElement as _,
    shimmer::ShimmerText,
    v_flex,
};
// use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use gpui_kit::component::scroll::ScrollableElement;
use crate::commands::{is_readable_image_path, open_bill, session_shows_carousel};

/// Events emitted by the OCR bill view for app-level effects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BillViewEvent {
    ImageRejected { path: String },
}

impl EventEmitter<BillViewEvent> for BillView {}
use crate::model::{Bill, BillId, BillWorkspace};
use crate::note::{NOTE_MAX_CHARS, NoteCommand, NoteDecorations, StickyStyle};

pub struct BillView {
    workspace: BillWorkspace,
    selected_bill_id: Option<BillId>,
    carousel: Entity<CarouselState>,
    _carousel_sub: Subscription,
    note: Entity<RichTextEditor>,
    _note_change: Subscription,
    _note_observe: Subscription,
    note_reload: bool,
    attachment_scroll: ScrollHandle,
}

impl BillView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let carousel = cx.new(|_| CarouselState::new(0));
        let _carousel_sub = cx.subscribe(&carousel, |this, _, event: &CarouselEvent, cx| {
            let CarouselEvent::Change(index) = event;
            this.select_bill_at(*index, cx);
        });
        let note = cx.new(|cx| {
            let mut rte = RichTextEditor::new(window, cx);
            rte.set_id_prefix("ocr-note", cx);
            rte.set_char_cap(Some(NOTE_MAX_CHARS), cx);
            rte.set_placeholder("Ghi chú", cx);
            rte
        });
        let _note_change = cx.subscribe(&note, |this, _rte, _: &RichTextEditorEvent, cx| {
            this.ensure_selected_bill();
            this.flush_note_to_bill(cx);
        });
        let _note_observe = cx.observe(&note, |this, _, cx| {
            this.ensure_selected_bill();
            this.flush_note_to_bill(cx);
        });
        Self {
            workspace: BillWorkspace::new(),
            selected_bill_id: None,
            carousel,
            _carousel_sub,
            note,
            _note_change,
            _note_observe,
            note_reload: false,
            attachment_scroll: ScrollHandle::new(),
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

    #[cfg(test)]
    pub(crate) fn carousel_control_id(&self, direction: &'static str) -> (ElementId, &'static str) {
        (
            ElementId::from(("carousel-control", self.carousel.entity_id())),
            direction,
        )
    }

    pub fn note_editor(&self, cx: &App) -> Entity<EditorState> {
        self.note.read(cx).editor().clone()
    }

    pub fn sticky(&self, cx: &App) -> StickyStyle {
        self.note.read(cx).sticky()
    }

    pub fn pull_editor_for_test(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.note
            .update(cx, |rte, cx| rte.pull_for_test(window, cx));
        self.flush_note_to_bill(cx);
    }

    pub fn select_bill_for_test(&mut self, id: BillId, cx: &mut Context<Self>) {
        self.flush_note_to_bill(cx);
        self.selected_bill_id = Some(id);
        self.note_reload = true;
        self.sync_carousel(cx);
        cx.notify();
    }

    pub fn open_paths(&mut self, paths: impl IntoIterator<Item = PathBuf>, cx: &mut Context<Self>) {
        self.flush_note_to_bill(cx);
        let mut added = 0;
        for path in paths {
            let Some(text) = path.to_str() else {
                continue;
            };
            if !is_readable_image_path(text) {
                cx.emit(BillViewEvent::ImageRejected {
                    path: text.to_owned(),
                });
                continue;
            }
            if let Some(id) = open_bill(&mut self.workspace, text) {
                self.selected_bill_id = Some(id);
                added += 1;
            }
        }
        if added > 0 {
            self.attachment_scroll
                .scroll_to_item(self.workspace.current_session().len().saturating_sub(1));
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
        let id = match self.selected_bill_id {
            Some(id) => id,
            None => return,
        };
        let text = self.note.read(cx).text(cx);
        let decorations = self.note.read(cx).decorations().clone();
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            bill.set_note(text);
            bill.set_note_decorations(decorations);
        }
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
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ensure_selected_bill();
        self.note
            .update(cx, |rte, cx| rte.apply_command(command, cx));
        self.flush_note_to_bill(cx);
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

    fn load_note_into_rte(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.selected_bill().map(|b| b.id().raw()).unwrap_or(0);
        let (text, decorations) = self
            .selected_bill()
            .map(|b| (b.note().to_string(), b.note_decorations().clone()))
            .unwrap_or_default();
        self.note.update(cx, |rte, cx| {
            rte.set_instance_id(id, cx);
            rte.load(text, decorations, window, cx);
        });
    }

    pub fn load_selected_into_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.load_note_into_rte(window, cx);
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
            self.load_note_into_rte(window, cx);
        } else {
            self.flush_note_to_bill(cx);
            if let Some(id) = self.selected_bill().map(|b| b.id().raw()) {
                self.note.update(cx, |rte, cx| rte.set_instance_id(id, cx));
            }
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
                    // .flex_1()
                    .child(
                        div().id("ocr-attachment").test_support().child(
                            AttachmentGroup::new("ocr-attachments")
                                .track_scroll(&self.attachment_scroll)
                                .children(
                                    self.workspace
                                        .current_session()
                                        .image_paths()
                                        .enumerate()
                                        .map(|(index, path)| {
                                            let path_buf = PathBuf::from(path);
                                            let name = path_buf
                                                .file_name()
                                                .and_then(|name| name.to_str())
                                                .unwrap_or(path).to_string();
                                            Attachment::new()
                                                .id(("ocr-attachment-image", index))
                                                .media(AttachmentMedia::new().src(path_buf))
                                                // .media(AttachmentMedia::new()
                                                //     .src("https://www.dreamstime.com/sample-jpeg-fluffy-white-pomeranian-puppy-sits-looks-camera-colorful-balls-front-image364720569")
                                                //     // .overlay(Icon::new(IconName::ArrowDownTray.solid()))
                                                // )
                                                .content(
                                                    AttachmentContent::new().title(
                                                        AttachmentTitle::new(name),
                                                    ),
                                                )
                                        }),
                                )
                                .child(
                                    Attachment::new()
                                        .id("ocr-attachment-plus")
                                        .media(
                                            AttachmentMedia::new()
                                                .child(Icon::new(IconName::Plus.solid())),
                                        )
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
                    ),
            )
            .child(
                // div()
                //     .id("ocr-image-scroll")
                //     .bg(gpui::blue())
                //     .test_support()
                //     .flex_1()
                //     .min_h_0()
                //     .w_full()
                //     .overflow_y_scrollbar()
                //     .map(|el| {
                //     }),
                if show_carousel {
                    v_flex()
                        .id("ocr-carousel")
                        .test_support()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .items_center()
                        .justify_center()
                        .child(
                            h_flex()
                                .w_full()
                                .items_center()
                                .gap_4()
                                .child(
                                    div()
                                        .id("ocr-carousel-previous-slot")
                                        .test_support()
                                        // .relative()
                                        // .flex_1()
                                        // .min_h_24()
                                        // .flex()
                                        // .items_center()
                                        // .justify_end()
                                        .child(CarouselPrevious::new(&self.carousel)
                                            .size_8()
                                            .rounded_full()
                                            .child(Icon::new(IconName::ChevronLeft.solid()))),
                                )
                                .child(
                                    div()
                                        .id("ocr-carousel-content-slot")
                                        .test_support()
                                        .relative()
                                        .flex_1()
                                        .min_w_0()
                                        .min_h_24()
                                        .child(
                                            Carousel::new(
                                                "ocr-carousel-root",
                                                &self.carousel,
                                            )
                                                .accessibility_label("Hóa đơn trong phiên")
                                                .w_full()
                                                .child(
                                                    CarouselContent::new(&self.carousel)
                                                        .children(
                                                            slides.iter().enumerate().map(
                                                                |(index, (id, path))| {
                                                                    let name =
                                                                        std::path::Path::new(
                                                                            path,
                                                                        )
                                                                            .file_name()
                                                                            .and_then(|n| {
                                                                                n.to_str()
                                                                            })
                                                                            .unwrap_or(path);
                                                                    CarouselItem::new(
                                                                        (
                                                                            "ocr-carousel-item",
                                                                            *id,
                                                                        ),
                                                                        index,
                                                                        &self.carousel,
                                                                    )
                                                                        // .child(Label::new(
                                                                        //     name.to_string(),
                                                                        // ))
                                                                        .child(bill_image(*id, path))
                                                                },
                                                            ),
                                                        ),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("ocr-carousel-next-slot")
                                        .test_support()
                                        // .relative()
                                        // .flex_1()
                                        // .min_h_24()
                                        // .flex()
                                        // .items_center()
                                        // .justify_start()
                                        .child(CarouselNext::new(&self.carousel)
                                            .size_8()
                                            .rounded_full()
                                            .child(Icon::new(IconName::ChevronRight.solid()))),
                                ),
                        )
                } else if let Some((id, path)) = selected {
                    div()
                        .id("ocr-carousel")
                        .test_support()
                        .flex_1()
                        .min_h_0()
                        .child(bill_image(id, &path))
                } else {

                    div()
                        .id("ocr-carousel")
                        .test_support()
                        .flex_1()
                        .min_h_0()
                        .child(Label::new("Chưa có ảnh"))
                }
            )
            // .when(loading, |el| {
            //     el.child(
            //         div()
            //             .id("ocr-shimmer")
            //             .test_support()
            //             .child(ShimmerText::new("Đang OCR…").id("ocr-shimmer-text")),
            //     )
            // })
            .child(self.note.clone())
    }
}
