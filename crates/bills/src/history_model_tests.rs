//! Module `history_model_tests` của crate `bills`, chứa các kiểu và hàm phục vụ capability tương ứng. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use crate::history::{
    HistoryLayout, filter_sessions_by_name, last_committed_ocr_text, seed_history_mock,
    session_display_name, session_ocr_is_loading,
};
use crate::model::BillWorkspace;

// Hàm `default_layout_is_list` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `default_layout_is_list` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn default_layout_is_list() {
    assert_eq!(HistoryLayout::default(), HistoryLayout::List);
}

// Hàm `three_layouts_are_distinct` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `three_layouts_are_distinct` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn three_layouts_are_distinct() {
    assert_ne!(HistoryLayout::List, HistoryLayout::Details);
    assert_ne!(HistoryLayout::Details, HistoryLayout::LargeIcon);
    assert_ne!(HistoryLayout::List, HistoryLayout::LargeIcon);
}

// Hàm `search_filters_sessions_by_name` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `search_filters_sessions_by_name` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn search_filters_sessions_by_name() {
    let mut workspace = BillWorkspace::new();
    seed_history_mock(&mut workspace);
    let all = filter_sessions_by_name(workspace.sessions(), "");
    assert_eq!(all.len(), 3);
    let hoa = filter_sessions_by_name(workspace.sessions(), "hoa-don");
    assert_eq!(hoa.len(), 1);
    assert_eq!(session_display_name(hoa[0]), "hoa-don-a");
    let none = filter_sessions_by_name(workspace.sessions(), "không-có");
    assert!(none.is_empty());
}

// Hàm `last_committed_skips_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `last_committed_skips_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn last_committed_skips_loading() {
    let mut workspace = BillWorkspace::new();
    seed_history_mock(&mut workspace);
    let loaded = workspace
        .sessions()
        .iter()
        .find(|s| session_display_name(s) == "hoa-don-a")
        .unwrap();
    assert_eq!(last_committed_ocr_text(loaded), Some("Tổng 200"));
    let loading = workspace
        .sessions()
        .iter()
        .find(|s| session_display_name(s) == "dang-ocr")
        .unwrap();
    assert!(session_ocr_is_loading(loading));
    assert!(last_committed_ocr_text(loading).is_none());
}

// Hàm `history_model_does_not_surface_notes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `history_model_does_not_surface_notes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn history_model_does_not_surface_notes() {
    let mut workspace = BillWorkspace::new();
    seed_history_mock(&mut workspace);
    let session = workspace.sessions().first().unwrap();
    assert!(!session.bills()[0].note().is_empty());
    let name = session_display_name(session);
    let committed = last_committed_ocr_text(session).unwrap();
    assert!(!name.contains("ghi chú"));
    assert!(!committed.contains("ghi chú"));
}

// Hàm `seeded_history_keeps_loading_session_without_committed_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `seeded_history_keeps_loading_session_without_committed_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn seeded_history_keeps_loading_session_without_committed_text() {
    let mut workspace = BillWorkspace::new();
    seed_history_mock(&mut workspace);

    let loading = workspace
        .sessions()
        .iter()
        .find(|session| session_display_name(session) == "dang-ocr")
        .expect("loading session");

    assert_eq!(loading.bills().len(), 1);
    assert_eq!(loading.bills()[0].path(), Some("dang-ocr.jpg"));
    assert!(loading.bills()[0].ocr().is_loading());
    assert!(last_committed_ocr_text(loading).is_none());
}
