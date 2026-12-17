use std::path::{Path, PathBuf};

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Selectable as _,
    button::{Button, ButtonVariants as _},
    carousel::{
        Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPrevious,
        CarouselState,
    },
    h_flex,
    input::{Input, InputEvent, InputState},
    label::Label,
    list::ListItem,
    scroll::ScrollableElement as _,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use ocr::{complete_loaded, OcrResult};

use crate::commands::{open_bill, session_shows_carousel};
use crate::model::{Bill, BillId, BillWorkspace, Session, SessionId};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HistoryLayout {
    #[default]
    List,
    Details,
    LargeIcon,
}

pub fn session_display_name(session: &Session) -> String {
    session
        .bills()
        .iter()
        .find_map(|bill| bill.path())
        .and_then(|path| Path::new(path).file_stem().and_then(|s| s.to_str()))
        .map(str::to_string)
        .unwrap_or_else(|| format!("Phiên {}", session.id().raw()))
}

pub fn filter_sessions_by_name<'a>(
    sessions: impl IntoIterator<Item = &'a Session>,
    query: &str,
) -> Vec<&'a Session> {
    let q = query.trim().to_lowercase();
    sessions
        .into_iter()
        .filter(|session| !session.is_empty())
        .filter(|session| {
            q.is_empty() || session_display_name(session).to_lowercase().contains(&q)
        })
        .collect()
}

/// Last committed OCR text in the session (mock). Loading jobs have no committed text.
pub fn last_committed_ocr_text(session: &Session) -> Option<&str> {
    session
        .bills()
        .iter()
        .rev()
        .find(|bill| bill.ocr().is_loaded())
        .and_then(|bill| bill.ocr().result().map(|r| r.text.as_str()))
}

pub fn session_ocr_is_loading(session: &Session) -> bool {
    session.iter_bills().any(|bill| bill.ocr().is_loading())
        && last_committed_ocr_text(session).is_none()
}

pub fn seed_history_mock(workspace: &mut BillWorkspace) {
    let first = open_bill(workspace, "hoa-don-a.jpg").expect("jpg");
    if let Some(bill) = workspace.current_session_mut().bill_mut(first) {
        bill.set_note("ghi chú không hiện trên lịch sử");
        let _ = complete_loaded(
            bill.ocr_mut(),
            OcrResult {
                text: "Tổng 100".into(),
            },
        );
    }
    let second = open_bill(workspace, "hoa-don-b.png").expect("png");
    if let Some(bill) = workspace.current_session_mut().bill_mut(second) {
        let _ = complete_loaded(
            bill.ocr_mut(),
            OcrResult {
                text: "Tổng 200".into(),
            },
        );
    }

    let other = workspace.add_session();
    if let Some(session) = workspace.session_mut(other) {
        let id = session.add_bill();
        if let Some(bill) = session.bill_mut(id) {
            bill.set_path("phieu-kho.jpg");
            let _ = ocr::start_loading(bill.ocr_mut(), "phieu-kho.jpg");
            let _ = complete_loaded(
                bill.ocr_mut(),
                OcrResult {
                    text: "Kho A".into(),
                },
            );
        }
    }

    let loading = workspace.add_session();
    if let Some(session) = workspace.session_mut(loading) {
        let id = session.add_bill();
        if let Some(bill) = session.bill_mut(id) {
            bill.set_path("dang-ocr.jpg");
            let _ = ocr::start_loading(bill.ocr_mut(), "dang-ocr.jpg");
        }
    }
}

pub struct HistoryView {
    workspace: BillWorkspace,
    layout: HistoryLayout,
    search: Entity<InputState>,
    _search_sub: Subscription,
    selected_session_id: Option<SessionId>,
    selected_bill_id: Option<BillId>,
    carousel: Entity<CarouselState>,
    _carousel_sub: Subscription,
}

impl HistoryView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut workspace = BillWorkspace::new();
        seed_history_mock(&mut workspace);
        tracing::info!(
            session_count = workspace.sessions().len(),
            "mock history initialized"
        );
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Tìm theo tên"));
        let _search_sub = cx.subscribe(&search, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let _ = input.read(cx).value();
                this.clamp_selection(cx);
                cx.notify();
            }
        });
        let carousel = cx.new(|_| CarouselState::new(0));
        let _carousel_sub = cx.subscribe(&carousel, |this, _, event: &CarouselEvent, cx| {
            let CarouselEvent::Change(index) = event;
            this.select_bill_at(*index, cx);
        });
        let selected_session_id = filter_sessions_by_name(workspace.sessions(), "")
            .first()
            .map(|s| s.id());
        let selected_bill_id = selected_session_id.and_then(|id| {
            workspace
                .session(id)
                .and_then(|s| s.bills().last().map(Bill::id))
        });
        let mut this = Self {
            workspace,
            layout: HistoryLayout::List,
            search,
            _search_sub,
            selected_session_id,
            selected_bill_id,
            carousel,
            _carousel_sub,
        };
        this.sync_carousel(cx);
        this
    }

    pub fn layout(&self) -> HistoryLayout {
        self.layout
    }

    pub fn set_layout(&mut self, layout: HistoryLayout, cx: &mut Context<Self>) {
        self.layout = layout;
        cx.notify();
    }

    pub fn search_query(&self, cx: &App) -> String {
        self.search.read(cx).value().to_string()
    }

    pub fn set_search(&mut self, query: impl Into<String>, window: &mut Window, cx: &mut Context<Self>) {
        let query = query.into();
        self.search.update(cx, |input, cx| {
            input.set_value(query, window, cx);
        });
        self.clamp_selection(cx);
        cx.notify();
    }

    pub fn workspace(&self) -> &BillWorkspace {
        &self.workspace
    }

    pub fn selected_session_id(&self) -> Option<SessionId> {
        self.selected_session_id
    }

    pub fn selected_bill_id(&self) -> Option<BillId> {
        self.selected_bill_id
    }

    pub fn visible_sessions(&self, cx: &App) -> Vec<SessionId> {
        filter_sessions_by_name(self.workspace.sessions(), &self.search_query(cx))
            .into_iter()
            .map(Session::id)
            .collect()
    }

    pub fn select_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.selected_session_id = Some(id);
        self.selected_bill_id = self
            .workspace
            .session(id)
            .and_then(|s| s.bills().last().map(Bill::id));
        self.sync_carousel(cx);
        cx.notify();
    }

    fn clamp_selection(&mut self, cx: &mut Context<Self>) {
        let visible = self.visible_sessions(cx);
        if let Some(id) = self.selected_session_id {
            if !visible.contains(&id) {
                self.selected_session_id = visible.first().copied();
                self.selected_bill_id = self
                    .selected_session_id
                    .and_then(|id| self.workspace.session(id))
                    .and_then(|s| s.bills().last().map(Bill::id));
                self.sync_carousel(cx);
            }
        }
    }

    fn select_bill_at(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(session) = self
            .selected_session_id
            .and_then(|id| self.workspace.session(id))
        {
            self.selected_bill_id = session.bills().get(index).map(Bill::id);
        }
        cx.notify();
    }

    fn sync_carousel(&mut self, cx: &mut Context<Self>) {
        let n = self
            .selected_session_id
            .and_then(|id| self.workspace.session(id).map(Session::len))
            .unwrap_or(0);
        let selected = self.selected_bill_id.and_then(|bill_id| {
            self.selected_session_id
                .and_then(|id| self.workspace.session(id))
                .and_then(|s| s.bills().iter().position(|bill| bill.id() == bill_id))
        });
        self.carousel.update(cx, |state, cx| {
            state.set_item_count(n, cx);
            if let Some(index) = selected {
                state.set_selected_index(index, cx);
            }
        });
    }

    fn selected_session(&self) -> Option<&Session> {
        self.selected_session_id
            .and_then(|id| self.workspace.session(id))
    }
}

fn history_result_panel(session: Option<&Session>, carousel: &Entity<CarouselState>) -> impl IntoElement {
    let loading = session.is_some_and(session_ocr_is_loading);
    let committed = session.and_then(last_committed_ocr_text);
    let slides: Vec<(u64, String)> = session
        .map(|s| {
            s.bills()
                .iter()
                .filter_map(|bill| bill.path().map(|p| (bill.id().raw(), p.to_string())))
                .collect()
        })
        .unwrap_or_default();
    let show_carousel = session_shows_carousel(slides.len());

    v_flex()
        .id("history-result")
        .test_support()
        .flex_1()
        .min_h_0()
        .gap_2()
        .when(show_carousel, |el| {
            el.child(
                div()
                    .id("history-carousel")
                    .test_support()
                    .w_full()
                    .child(
                        Carousel::new("history-carousel-root", carousel)
                            .accessibility_label("Hóa đơn trong phiên")
                            .w_full()
                            .child(
                                CarouselContent::new(carousel).children(
                                    slides.iter().enumerate().map(|(index, (id, path))| {
                                        let name = Path::new(path)
                                            .file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or(path);
                                        CarouselItem::new(
                                            ("history-carousel-item", *id),
                                            index,
                                            carousel,
                                        )
                                        .child(Label::new(name.to_string()))
                                    }),
                                ),
                            )
                            .child(CarouselPrevious::new(carousel))
                            .child(CarouselNext::new(carousel)),
                    ),
            )
        })
        .map(|el| {
            if loading {
                el.child(Label::new("Đang OCR…"))
            } else if let Some(text) = committed {
                el.child(
                    div()
                        .id("history-ocr-text")
                        .test_support()
                        .child(Label::new(text.to_string())),
                )
            } else {
                el.child(Label::new("Chưa có kết quả OCR đã chốt"))
            }
        })
}

impl Render for HistoryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let query = self.search_query(cx);
        let sessions: Vec<(SessionId, String, Option<String>, bool)> =
            filter_sessions_by_name(self.workspace.sessions(), &query)
                .into_iter()
                .map(|session| {
                    (
                        session.id(),
                        session_display_name(session),
                        last_committed_ocr_text(session).map(str::to_string),
                        session_shows_carousel(session.len()),
                    )
                })
                .collect();
        let layout = self.layout;
        let selected = self.selected_session_id;
        let selected_session = self.selected_session();
        let selected_path = self.selected_bill_id.and_then(|id| {
            selected_session
                .and_then(|s| s.bill(id))
                .and_then(|b| b.path().map(|p| (b.id().raw(), p.to_string())))
        });

        v_flex()
            .id("history-page")
            .test_support()
            .size_full()
            .gap_2()
            .p_4()
            .min_h_0()
            .child(Label::new("Lịch sử OCR"))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Input::new(&self.search)
                            .id("history-search")
                            .w_full(),
                    )
                    .child(
                        Button::new("history-layout-list")
                            .ghost()
                            .label("Danh sách")
                            .selected(layout == HistoryLayout::List)
                            .on_click({
                                let this = this.clone();
                                move |_, _, cx| {
                                    let _ = this.update(cx, |view, cx| {
                                        view.set_layout(HistoryLayout::List, cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("history-layout-details")
                            .ghost()
                            .label("Chi tiết")
                            .selected(layout == HistoryLayout::Details)
                            .on_click({
                                let this = this.clone();
                                move |_, _, cx| {
                                    let _ = this.update(cx, |view, cx| {
                                        view.set_layout(HistoryLayout::Details, cx);
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("history-layout-icons")
                            .ghost()
                            .label("Biểu tượng lớn")
                            .selected(layout == HistoryLayout::LargeIcon)
                            .on_click({
                                let this = this.clone();
                                move |_, _, cx| {
                                    let _ = this.update(cx, |view, cx| {
                                        view.set_layout(HistoryLayout::LargeIcon, cx);
                                    });
                                }
                            }),
                    ),
            )
            .child(
                div()
                    .id("history-body")
                    .test_support()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(match layout {
                        HistoryLayout::List => div()
                            .id("history-list")
                            .test_support()
                            .child(v_flex().gap_1().children(sessions.iter().map(
                                |(id, name, _, _)| {
                                    let sid = *id;
                                    ListItem::new(("history-session", sid.raw()))
                                        .selected(selected == Some(sid))
                                        .on_click({
                                            let this = this.clone();
                                            move |_, _, cx| {
                                                let _ = this.update(cx, |view, cx| {
                                                    view.select_session(sid, cx);
                                                });
                                            }
                                        })
                                        .child(Label::new(name.clone()))
                                },
                            )))
                            .into_any_element(),
                        HistoryLayout::Details => div()
                            .id("history-details")
                            .test_support()
                            .child(
                                v_flex()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .id("history-details-header")
                                            .test_support()
                                            .gap_4()
                                            .child(Label::new("Phiên"))
                                            .child(Label::new("Kết quả")),
                                    )
                                    .children(sessions.iter().map(|(id, name, summary, _)| {
                                        let sid = *id;
                                        let summary = summary
                                            .clone()
                                            .unwrap_or_else(|| "—".to_string());
                                        h_flex()
                                            .id(("history-session", sid.raw()))
                                            .test_support()
                                            .gap_4()
                                            .on_click({
                                                let this = this.clone();
                                                move |_, _, cx| {
                                                    let _ = this.update(cx, |view, cx| {
                                                        view.select_session(sid, cx);
                                                    });
                                                }
                                            })
                                            .child(Label::new(name.clone()))
                                            .child(Label::new(summary))
                                    })),
                            )
                            .into_any_element(),
                        HistoryLayout::LargeIcon => div()
                            .id("history-icons")
                            .test_support()
                            .child(h_flex().gap_3().flex_wrap().children(
                                sessions.iter().map(|(id, name, _, _)| {
                                    let sid = *id;
                                    let path = self
                                        .workspace
                                        .session(sid)
                                        .and_then(|s| s.bills().first())
                                        .and_then(Bill::path)
                                        .unwrap_or("")
                                        .to_string();
                                    v_flex()
                                        .id(("history-icon", sid.raw()))
                                        .test_support()
                                        .gap_1()
                                        .on_click({
                                            let this = this.clone();
                                            move |_, _, cx| {
                                                let _ = this.update(cx, |view, cx| {
                                                    view.select_session(sid, cx);
                                                });
                                            }
                                        })
                                        .child(
                                            img(PathBuf::from(path))
                                                .id(("history-icon-img", sid.raw()))
                                                .w_24()
                                                .h_24()
                                                .object_fit(ObjectFit::Contain),
                                        )
                                        .child(Label::new(name.clone()))
                                }),
                            ))
                            .into_any_element(),
                    }),
            )
            .when_some(selected_path, |el, (bill_id, path)| {
                el.child(
                    img(PathBuf::from(path))
                        .id(("history-image", bill_id))
                        .w_full()
                        .h_24()
                        .object_fit(ObjectFit::Contain),
                )
            })
            .child(history_result_panel(self.selected_session(), &self.carousel))
    }
}
