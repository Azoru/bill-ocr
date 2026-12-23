//! Mô hình và view lịch sử session, tìm kiếm, chọn session và hiển thị OCR đã commit. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::path::{Path, PathBuf};

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Selectable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input, InputEvent, InputState},
    label::Label,
    list::ListItem,
    scroll::ScrollableElement as _,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use ocr::{OcrResult, complete_loaded};

use crate::commands::open_bill;
use crate::model::{Bill, BillId, BillWorkspace, Session, SessionId};

/// Enum `HistoryLayout` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `HistoryLayout` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HistoryLayout {
    #[default]
    List,
    Details,
    LargeIcon,
}

/// Hàm `session_display_name` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `session_display_name` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn session_display_name(session: &Session) -> String {
    session
        .bills()
        .iter()
        .find_map(|bill| bill.path())
        .and_then(|path| Path::new(path).file_stem().and_then(|s| s.to_str()))
        .map(str::to_string)
        .unwrap_or_else(|| format!("Phiên {}", session.id().raw()))
}

/// Hàm `filter_sessions_by_name` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `filter_sessions_by_name` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn filter_sessions_by_name<'a>(
    sessions: impl IntoIterator<Item = &'a Session>,
    query: &str,
) -> Vec<&'a Session> {
    let q = query.trim().to_lowercase();
    sessions
        .into_iter()
        .filter(|session| !session.is_empty())
        .filter(|session| q.is_empty() || session_display_name(session).to_lowercase().contains(&q))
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

/// Hàm `session_ocr_is_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `session_ocr_is_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn session_ocr_is_loading(session: &Session) -> bool {
    session.iter_bills().any(|bill| bill.ocr().is_loading())
        && last_committed_ocr_text(session).is_none()
}

/// Hàm `seed_history_mock` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `seed_history_mock` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
    if let Some(session) = workspace.session_mut(other)
        && let Ok(id) = session.add_bill()
        && let Some(bill) = session.bill_mut(id)
    {
        bill.set_path("phieu-kho.jpg");
        let _ = ocr::start_loading(bill.ocr_mut(), "phieu-kho.jpg");
        let _ = complete_loaded(
            bill.ocr_mut(),
            OcrResult {
                text: "Kho A".into(),
            },
        );
    }

    let loading = workspace.add_session();
    if let Some(session) = workspace.session_mut(loading)
        && let Ok(id) = session.add_bill()
        && let Some(bill) = session.bill_mut(id)
    {
        bill.set_path("dang-ocr.jpg");
        let _ = ocr::start_loading(bill.ocr_mut(), "dang-ocr.jpg");
    }
}

/// Kiểu `HistoryView` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `HistoryView` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct HistoryView {
    workspace: BillWorkspace,
    layout: HistoryLayout,
    search: Entity<InputState>,
    _search_sub: Subscription,
    selected_session_id: Option<SessionId>,
    selected_bill_id: Option<BillId>,
}

// Khối `impl` liên kết hành vi của `HistoryView` với các trait hoặc method được khai báo bên trong.
impl HistoryView {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
        let selected_session_id = filter_sessions_by_name(workspace.sessions(), "")
            .first()
            .map(|s| s.id());
        let selected_bill_id = selected_session_id.and_then(|id| {
            workspace
                .session(id)
                .and_then(|s| s.bills().last().map(Bill::id))
        });
        Self {
            workspace,
            layout: HistoryLayout::List,
            search,
            _search_sub,
            selected_session_id,
            selected_bill_id,
        }
    }

    /// Hàm `layout` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `layout` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn layout(&self) -> HistoryLayout {
        self.layout
    }

    /// Hàm `set_layout` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_layout` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_layout(&mut self, layout: HistoryLayout, cx: &mut Context<Self>) {
        self.layout = layout;
        cx.notify();
    }

    /// Hàm `search_query` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `search_query` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn search_query(&self, cx: &App) -> String {
        self.search.read(cx).value().to_string()
    }

    /// Hàm `set_search` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_search` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_search(
        &mut self,
        query: impl Into<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let query = query.into();
        self.search.update(cx, |input, cx| {
            input.set_value(query, window, cx);
        });
        self.clamp_selection(cx);
        cx.notify();
    }

    /// Hàm `workspace` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `workspace` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn workspace(&self) -> &BillWorkspace {
        &self.workspace
    }

    /// Hàm `selected_session_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `selected_session_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn selected_session_id(&self) -> Option<SessionId> {
        self.selected_session_id
    }

    /// Hàm `selected_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `selected_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn selected_bill_id(&self) -> Option<BillId> {
        self.selected_bill_id
    }

    /// Hàm `visible_sessions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `visible_sessions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn visible_sessions(&self, cx: &App) -> Vec<SessionId> {
        filter_sessions_by_name(self.workspace.sessions(), &self.search_query(cx))
            .into_iter()
            .map(Session::id)
            .collect()
    }

    /// Hàm `select_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `select_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn select_session(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.selected_session_id = Some(id);
        self.selected_bill_id = self
            .workspace
            .session(id)
            .and_then(|s| s.bills().last().map(Bill::id));
        cx.notify();
    }

    // Hàm `clamp_selection` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `clamp_selection` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn clamp_selection(&mut self, cx: &mut Context<Self>) {
        let visible = self.visible_sessions(cx);
        if let Some(id) = self.selected_session_id
            && !visible.contains(&id)
        {
            self.selected_session_id = visible.first().copied();
            self.selected_bill_id = self
                .selected_session_id
                .and_then(|id| self.workspace.session(id))
                .and_then(|s| s.bills().last().map(Bill::id));
        }
    }

    // Hàm `selected_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `selected_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn selected_session(&self) -> Option<&Session> {
        self.selected_session_id
            .and_then(|id| self.workspace.session(id))
    }
}

// Hàm `history_result_panel` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `history_result_panel` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn history_result_panel(session: Option<&Session>) -> impl IntoElement {
    let loading = session.is_some_and(session_ocr_is_loading);
    let committed = session.and_then(last_committed_ocr_text);

    v_flex()
        .id("history-result")
        .test_support()
        .flex_1()
        .min_h_0()
        .gap_2()
        .child(if loading {
            Label::new("Đang OCR…").into_any_element()
        } else if let Some(text) = committed {
            div()
                .id("history-ocr-text")
                .test_support()
                .child(Label::new(text.to_string()))
                .into_any_element()
        } else {
            Label::new("Chưa có kết quả OCR đã chốt").into_any_element()
        })
}

// Khối `impl` liên kết hành vi của `HistoryView` với các trait hoặc method được khai báo bên trong.
impl Render for HistoryView {
    // Hàm `render` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `render` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.weak_entity();
        let query = self.search_query(cx);
        let sessions: Vec<(SessionId, String, Option<String>)> =
            filter_sessions_by_name(self.workspace.sessions(), &query)
                .into_iter()
                .map(|session| {
                    (
                        session.id(),
                        session_display_name(session),
                        last_committed_ocr_text(session).map(str::to_string),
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
                    .child(Input::new(&self.search).id("history-search").w_full())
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
                                |(id, name, _)| {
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
                                    .children(sessions.iter().map(|(id, name, summary)| {
                                        let sid = *id;
                                        let summary =
                                            summary.clone().unwrap_or_else(|| "—".to_string());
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
                            .child(h_flex().gap_3().flex_wrap().children(sessions.iter().map(
                                |(id, name, _)| {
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
                                },
                            )))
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
            .child(history_result_panel(self.selected_session()))
    }
}
