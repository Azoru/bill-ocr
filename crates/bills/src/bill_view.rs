//! View chính của một bill, gồm ảnh, preview OCR, note và trạng thái xử lý. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::path::PathBuf;

use app_assets::IconName;
use components::{RichTextEditor, RichTextEditorEvent};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Icon,
    attachment::{
        Attachment, AttachmentContent, AttachmentGroup, AttachmentMedia, AttachmentTitle,
    },
    input::EditorState,
    label::Label,
    v_flex,
};
use gpui_kit::*;
use ocr::{run_deepinfra_document_with_permit, OcrRequest, DeepInfraConfig};
use services::Services;
use settings::{settings_store, AppSettings};

use crate::attachment_store::AttachmentStore;
use crate::commands::{is_readable_image_path, try_open_bill};
use crate::model::{Bill, BillId, BillWorkspace};
use crate::note::{NOTE_MAX_CHARS, NoteCommand, NoteDecorations, StickyStyle};
use crate::persistence::WorkspaceStore;

/// Events emitted by the OCR bill view for app-level effects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BillViewEvent {
    ImageRejected { path: String },
}

// Khối `impl` liên kết hành vi của `EventEmitter` với các trait hoặc method được khai báo bên trong.
impl EventEmitter<BillViewEvent> for BillView {}

/// Kiểu `BillView` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `BillView` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct BillView {
    workspace: BillWorkspace,
    store: Option<WorkspaceStore>,
    note: Entity<RichTextEditor>,
    _note_change: Subscription,
    _note_observe: Subscription,
    note_reload: bool,
    attachment_scroll: ScrollHandle,
}

// Khối `impl` liên kết hành vi của `BillView` với các trait hoặc method được khai báo bên trong.
impl BillView {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = if cfg!(test) {
            None
        } else {
            WorkspaceStore::open_default().ok()
        };
        let workspace = store
            .as_ref()
            .and_then(|store| store.load().ok())
            .unwrap_or_default();
        let note = cx.new(|cx| {
            let mut rte = RichTextEditor::new(window, cx);
            rte.set_id_prefix("ocr-note", cx);
            rte.set_char_cap(Some(NOTE_MAX_CHARS), cx);
            rte.set_placeholder("Ghi chú", cx);
            rte
        });
        let _note_change = cx.subscribe(&note, |this, _rte, _: &RichTextEditorEvent, cx| {
            this.flush_note_to_bill(cx);
        });
        let _note_observe = cx.observe(&note, |this, _, cx| {
            this.flush_note_to_bill(cx);
        });
        Self {
            workspace,
            store,
            note,
            _note_change,
            _note_observe,
            note_reload: true,
            attachment_scroll: ScrollHandle::new(),
        }
    }

    /// Hàm `workspace` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `workspace` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn workspace(&self) -> &BillWorkspace {
        &self.workspace
    }

    /// Hàm `workspace_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `workspace_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn workspace_mut(&mut self) -> &mut BillWorkspace {
        &mut self.workspace
    }

    /// Hàm `selected_bill_id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `selected_bill_id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn selected_bill_id(&self) -> Option<BillId> {
        self.workspace.current_session().selected_bill_id()
    }

    /// Hàm `selected_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `selected_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn selected_bill(&self) -> Option<&Bill> {
        let id = self.selected_bill_id()?;
        self.workspace.current_session().bill(id)
    }

    /// Hàm `selected_ocr_view_state` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `selected_ocr_view_state` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn selected_ocr_view_state(&self) -> Option<(usize, bool, Option<String>)> {
        let bill = self.selected_bill()?;
        Some((
            bill.ocr_progress().current_step().index(),
            bill.ocr_progress().state() == ocr::OcrRequestState::Completed && bill.ocr().is_loaded(),
            bill.ocr().result().map(|result| result.text.clone()),
        ))
    }

    /// Hàm `note_editor` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `note_editor` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn note_editor(&self, cx: &App) -> Entity<EditorState> {
        self.note.read(cx).editor().clone()
    }

    /// Hàm `sticky` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `sticky` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn sticky(&self, cx: &App) -> StickyStyle {
        self.note.read(cx).sticky()
    }

    /// Hàm `pull_editor_for_test` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `pull_editor_for_test` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn pull_editor_for_test(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.note
            .update(cx, |rte, cx| rte.pull_for_test(window, cx));
        self.flush_note_to_bill(cx);
    }

    /// Hàm `select_bill_for_test` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `select_bill_for_test` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn select_bill_for_test(&mut self, id: BillId, cx: &mut Context<Self>) {
        self.select_bill(id, cx);
    }

    /// Hàm `open_paths` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `open_paths` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn open_paths(&mut self, paths: impl IntoIterator<Item = PathBuf>, cx: &mut Context<Self>) {
        self.flush_note_to_bill(cx);
        let mut added = 0;
        let mut opened_ids = Vec::new();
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
            match try_open_bill(&mut self.workspace, text) {
                Ok(id) => {
                    if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
                        let _ = bill
                            .ocr_progress_mut()
                            .set_state(ocr::OcrRequestState::Queued);
                    }
                    self.workspace
                        .current_session_mut()
                        .set_selected_bill_id(Some(id));
                    opened_ids.push(id);
                    added += 1;
                }
                Err(error) => {
                    tracing::debug!(?error, path = text, "image rejected");
                    cx.emit(BillViewEvent::ImageRejected {
                        path: text.to_owned(),
                    });
                }
            }
        }
        if added > 0 {
            self.attachment_scroll
                .scroll_to_item(self.workspace.current_session().len() + 1);
            self.note_reload = true;
            self.persist();
            cx.notify();
            for id in opened_ids {
                // self.start_mock_ocr(id, cx);
                self.start_ocr(id, cx);
            }
        }
    }

    // Hàm `start_mock_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `start_mock_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    // fn start_mock_ocr(&mut self, id: BillId, cx: &mut Context<Self>) {
    //     let delay = ocr::random_grammar_check_delay();
    //     cx.spawn(async move |this, cx| {
    //         let can_continue = this
    //             .update(cx, |this, cx| {
    //                 let Some(bill) = this.workspace.current_session_mut().bill_mut(id) else {
    //                     return false;
    //                 };
    //                 let request = bill.ocr_progress_mut();
    //                 if request.set_state(ocr::OcrRequestState::Analyzing).is_err() {
    //                     return false;
    //                 }
    //
    //
    //
    //                 let _ = request.set_state(ocr::OcrRequestState::Validating);
    //                 let _ = request.set_state(ocr::OcrRequestState::GrammarChecking);
    //                 cx.notify();
    //                 true
    //             })
    //             .unwrap_or(false);
    //         if !can_continue {
    //             return;
    //         }
    //
    //         cx.background_executor().timer(delay).await;
    //         let _ = this.update(cx, |this, cx| {
    //             let Some(bill) = this.workspace.current_session_mut().bill_mut(id) else {
    //                 return;
    //             };
    //             if bill
    //                 .ocr_progress_mut()
    //                 .set_state(ocr::OcrRequestState::Completed)
    //                 .is_ok()
    //             {
    //                 let _ = ocr::complete_loaded(
    //                     bill.ocr_mut(),
    //                     ocr::OcrResult {
    //                         text: "mock".into(),
    //                     },
    //                 );
    //                 this.persist();
    //                 cx.notify();
    //             }
    //         });
    //     })
    //     .detach();
    // }

    // Hàm `start_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `start_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn start_ocr(&mut self, id: BillId, cx: &mut Context<Self>) {
        let delay = ocr::random_grammar_check_delay();
        cx.spawn(async move |this, cx| {
            let can_continue = this
                .update(cx, |this, cx| {
                    let Some(bill) = this.workspace.current_session_mut().bill_mut(id) else {
                        return false;
                    };

                    let Some(image_path) = bill.path() else {
                        return false;
                    };
                    let image_path = PathBuf::from(image_path);

                    let progress = bill.ocr_progress_mut();
                    if progress.set_state(ocr::OcrRequestState::Analyzing).is_err() {
                        return false;
                    }

                    let store = settings_store(cx);
                    let Ok(api_key) = store.credential_service().resolve_api_key() else {
                        return false;
                    };
                    let Ok(config) = DeepInfraConfig::new(api_key) else {
                        return false;
                    };

                    let Some(services) = cx.try_global::<Services>()  else {
                        tracing::error!("Ứng dụng chưa khởi tạo services hoặc việc khởi tạo service thất bại");
                        return false;
                    };

                    let queue = services.ocr().read(cx).queue();

                    let handle = queue.submit(move |_, permit| async move {
                        run_deepinfra_document_with_permit( &config, &image_path, &permit).await
                    });

                    let _ = progress.set_state(ocr::OcrRequestState::Validating);
                    let _ = progress.set_state(ocr::OcrRequestState::GrammarChecking);
                    cx.notify();
                    true
                })
                .unwrap_or(false);
            if !can_continue {
                return;
            }

            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |this, cx| {
                let Some(bill) = this.workspace.current_session_mut().bill_mut(id) else {
                    return;
                };
                if bill
                    .ocr_progress_mut()
                    .set_state(ocr::OcrRequestState::Completed)
                    .is_ok()
                {
                    let _ = ocr::complete_loaded(
                        bill.ocr_mut(),
                        ocr::OcrResult {
                            text: "mock".into(),
                        },
                    );
                    this.persist();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Hàm `complete_selected_mock_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `complete_selected_mock_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn complete_selected_mock_ocr(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.selected_bill_id() else {
            return false;
        };
        let Some(bill) = self.workspace.current_session_mut().bill_mut(id) else {
            return false;
        };
        let request_completed = bill
            .ocr_progress_mut()
            .set_state(ocr::OcrRequestState::Completed)
            .is_ok();
        let ok = request_completed
            && ocr::complete_loaded(
                bill.ocr_mut(),
                ocr::OcrResult {
                    text: "mock".into(),
                },
            )
            .is_ok();
        if ok {
            self.persist();
            cx.notify();
        }
        ok
    }

    /// Hàm `fail_selected_mock_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `fail_selected_mock_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn fail_selected_mock_ocr(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.selected_bill_id() else {
            return false;
        };
        let Some(bill) = self.workspace.current_session_mut().bill_mut(id) else {
            return false;
        };
        let request_failed = bill
            .ocr_progress_mut()
            .set_state(ocr::OcrRequestState::Failed)
            .is_ok();
        let ok = request_failed && ocr::fail(bill.ocr_mut(), "mock").is_ok();
        if ok {
            self.persist();
            cx.notify();
        }
        ok
    }

    /// Hàm `prompt_open_images` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `prompt_open_images` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `persist` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `persist` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn persist(&self) {
        if let Some(store) = &self.store
            && let Err(error) = store.save(&self.workspace)
        {
            tracing::warn!(?error, "failed to persist workspace");
        }
    }

    // Hàm `select_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `select_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn select_bill(&mut self, id: BillId, cx: &mut Context<Self>) {
        if self.workspace.current_session().bill(id).is_none() {
            return;
        }
        self.flush_note_to_bill(cx);
        self.workspace
            .current_session_mut()
            .set_selected_bill_id(Some(id));
        self.note_reload = true;
        self.persist();
        cx.notify();
    }

    // Hàm `ensure_selected_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `ensure_selected_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn ensure_selected_bill(&mut self) -> Option<BillId> {
        let session = self.workspace.current_session();
        if let Some(id) = session.selected_bill_id() {
            if session.bill(id).is_some() {
                return Some(id);
            }
            let lower = session
                .bills()
                .iter()
                .map(Bill::id)
                .filter(|candidate| candidate.raw() < id.raw())
                .max_by_key(|candidate| candidate.raw());
            let higher = session
                .bills()
                .iter()
                .map(Bill::id)
                .filter(|candidate| candidate.raw() > id.raw())
                .min_by_key(|candidate| candidate.raw());
            let fallback = lower.or(higher);
            self.workspace
                .current_session_mut()
                .set_selected_bill_id(fallback);
            self.persist();
            return fallback;
        }
        let fallback = session.bills().last().map(Bill::id);
        self.workspace
            .current_session_mut()
            .set_selected_bill_id(fallback);
        if fallback.is_some() {
            self.persist();
        }
        fallback
    }

    // Hàm `flush_note_to_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `flush_note_to_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn flush_note_to_bill(&mut self, cx: &mut App) {
        let Some(id) = self.selected_bill_id() else {
            return;
        };
        let text = self.note.read(cx).text(cx);
        let decorations = self.note.read(cx).decorations().clone();
        let Some(bill) = self.workspace.current_session_mut().bill_mut(id) else {
            return;
        };
        bill.set_note(text);
        bill.set_note_decorations(decorations);
        self.persist();
    }

    // Hàm `remove_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `remove_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn remove_bill(&mut self, bill_id: BillId, cx: &mut Context<Self>) {
        let selected = self.selected_bill_id() == Some(bill_id);
        let path = self
            .workspace
            .current_session()
            .bill(bill_id)
            .and_then(Bill::path)
            .map(str::to_owned);
        let Some(removed) = self.workspace.current_session_mut().remove_bill(bill_id) else {
            return;
        };
        if let Some(path) = path.as_deref()
            && let Ok(store) = AttachmentStore::default_store()
            && store.stored_path(path).is_file()
            && let Err(error) = store.remove(path)
        {
            tracing::warn!(?error, path, "failed to remove managed attachment");
        }
        tracing::debug!(bill_id = removed.id().raw(), "bill removed");
        if selected {
            self.ensure_selected_bill();
            self.note_reload = true;
        }
        self.persist();
        cx.notify();
    }

    /// Hàm `insert_note_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `insert_note_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn insert_note_text(&mut self, chunk: &str, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.ensure_selected_bill() else {
            return false;
        };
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
            self.persist();
        }
        cx.notify();
        ok
    }

    /// Hàm `apply_note_command` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `apply_note_command` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn apply_note_command(
        &mut self,
        command: NoteCommand,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.ensure_selected_bill().is_none() {
            return;
        }
        self.note
            .update(cx, |rte, cx| rte.apply_command(command, cx));
        self.flush_note_to_bill(cx);
        cx.notify();
    }

    /// Hàm `set_note_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_note_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_note_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        let Some(id) = self.ensure_selected_bill() else {
            return;
        };
        if let Some(bill) = self.workspace.current_session_mut().bill_mut(id) {
            bill.set_note(text);
            bill.set_note_decorations(NoteDecorations::default());
        }
        self.note_reload = true;
        self.persist();
        cx.notify();
    }

    // Hàm `load_note_into_rte` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `load_note_into_rte` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    /// Hàm `load_selected_into_editor` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `load_selected_into_editor` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn load_selected_into_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.load_note_into_rte(window, cx);
    }
}

// Hàm `managed_or_relative_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `managed_or_relative_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn managed_or_relative_path(path: &str) -> PathBuf {
    if let Ok(store) = AttachmentStore::default_store() {
        let managed = store.stored_path(path);
        if managed.is_file() {
            return managed;
        }
    }
    PathBuf::from(path)
}

// Hàm `bill_image` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `bill_image` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn bill_image(id: u64, path: &str) -> impl IntoElement {
    div().id(("ocr-image", id)).test_support().flex_1().child(
        img(managed_or_relative_path(path))
            .id(("ocr-image-src", id))
            .size_full()
            .object_fit(ObjectFit::Contain),
    )
}

// Khối `impl` liên kết hành vi của `BillView` với các trait hoặc method được khai báo bên trong.
impl Render for BillView {
    // Hàm `render` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `render` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.note_reload {
            self.note_reload = false;
            self.load_note_into_rte(window, cx);
        } else if let Some(id) = self.selected_bill().map(|b| b.id().raw()) {
            self.note.update(cx, |rte, cx| rte.set_instance_id(id, cx));
        }
        let selected = self
            .selected_bill()
            .and_then(|bill| bill.path().map(|path| (bill.id().raw(), path.to_owned())));

        v_flex()
            .id("ocr-image-ui")
            .test_support()
            .size_full()
            .overflow_scroll()
            .child(
                AttachmentGroup::new("image-attachments")
                    .track_scroll(&self.attachment_scroll)
                    .children(self.workspace.current_session().image_paths_with_id().map(
                        |(bill_id, path)| {
                            let path_buf = managed_or_relative_path(path);
                            let name = self
                                .workspace
                                .current_session()
                                .bill(bill_id)
                                .and_then(Bill::display_name)
                                .unwrap_or(path)
                                .to_owned();
                            Attachment::new()
                                .id(("ocr-attachment-image", bill_id.raw()))
                                .media(AttachmentMedia::new().src(path_buf))
                                .content(AttachmentContent::new().title(AttachmentTitle::new(name)))
                                .on_remove(cx.listener(move |this, _, _, cx| {
                                    this.remove_bill(bill_id, cx);
                                }))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.select_bill(bill_id, cx);
                                }))
                        },
                    ))
                    .child(
                        Attachment::new()
                            .id("ocr-attachment-plus")
                            .media(AttachmentMedia::new().child(Icon::new(IconName::Plus.solid())))
                            .content(
                                AttachmentContent::new().title(AttachmentTitle::new("Thêm ảnh")),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.prompt_open_images(cx);
                            })),
                    ),
            )
            .child(if let Some((id, path)) = selected {
                div().flex_1().child(bill_image(id, &path))
            } else {
                div().size_full().flex_1().child(Label::new("Chưa có ảnh"))
            })
            .child(div().flex_shrink_0().child(self.note.clone()))
    }
}
