//! Module `storage_tests` của crate `bills`, chứa các kiểu và hàm phục vụ capability tương ứng. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::fs;
use std::path::PathBuf;

use ocr::{OcrResult, complete_loaded, fail};

use crate::attachment_store::AttachmentStore;
use crate::model::BillWorkspace;
use crate::persistence::WorkspaceStore;

// Hàm `test_root` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `test_root` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn test_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bill-ocr-{name}-{}", std::process::id()));
    fs::create_dir_all(&root).expect("test root");
    root
}

// Hàm `attachment_store_copies_existing_file_under_managed_root` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `attachment_store_copies_existing_file_under_managed_root` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn attachment_store_copies_existing_file_under_managed_root() {
    let root = test_root("attachments");
    let source = root.join("source.jpg");
    fs::write(&source, b"image bytes").expect("source image");

    let store = AttachmentStore::new(root.join("data/images")).expect("attachment store");
    let key = store.store_file(&source).expect("stored attachment");

    assert!(!key.is_empty());
    assert!(!key.starts_with('/'));
    assert!(root.join("data/images").join(&key).is_file());
    assert_ne!(root.join("data/images").join(&key), source);

    fs::remove_dir_all(root).expect("cleanup");
}

// Hàm `workspace_sqlite_round_trip_preserves_complete_workspace_state` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `workspace_sqlite_round_trip_preserves_complete_workspace_state` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn workspace_sqlite_round_trip_preserves_complete_workspace_state() {
    let root = test_root("sqlite");
    let db_path = root.join("workspace.sqlite");
    let mut workspace = BillWorkspace::new();
    let first = workspace
        .current_session_mut()
        .add_bill()
        .expect("bill ID available");
    let second = workspace
        .current_session_mut()
        .add_bill()
        .expect("bill ID available");
    workspace
        .current_session_mut()
        .bill_mut(first)
        .expect("first bill")
        .set_note("ghi chú ễ");
    workspace
        .current_session_mut()
        .bill_mut(first)
        .expect("first bill")
        .set_path("data/images/first.jpg");
    workspace
        .current_session_mut()
        .bill_mut(first)
        .expect("first bill")
        .ocr_mut()
        .start_loading("data/images/first.jpg")
        .expect("start OCR");
    complete_loaded(
        workspace
            .current_session_mut()
            .bill_mut(first)
            .expect("first bill")
            .ocr_mut(),
        OcrResult {
            text: "Kết quả".into(),
        },
    )
    .expect("complete OCR");
    workspace
        .current_session_mut()
        .bill_mut(second)
        .expect("second bill")
        .ocr_mut()
        .start_loading("data/images/second.jpg")
        .expect("start OCR");
    fail(
        workspace
            .current_session_mut()
            .bill_mut(second)
            .expect("second bill")
            .ocr_mut(),
        "interrupted",
    )
    .expect("fail OCR");
    workspace
        .current_session_mut()
        .set_selected_bill_id(Some(second));
    workspace.recent_mut().push("data/images/first.jpg");

    let store = WorkspaceStore::open(&db_path).expect("SQLite store");
    store.save(&workspace).expect("save workspace");
    let loaded = store.load().expect("load workspace");

    assert_eq!(loaded.current_session().len(), 2);
    assert_eq!(loaded.current_session().selected_bill_id(), Some(second));
    assert_eq!(
        loaded.current_session().bill(first).unwrap().note(),
        "ghi chú ễ"
    );
    assert!(
        loaded
            .current_session()
            .bill(first)
            .unwrap()
            .ocr()
            .is_loaded()
    );
    assert_eq!(
        loaded
            .current_session()
            .bill(first)
            .unwrap()
            .ocr()
            .result()
            .unwrap()
            .text,
        "Kết quả"
    );
    assert!(
        loaded
            .current_session()
            .bill(second)
            .unwrap()
            .ocr()
            .is_failed()
    );
    assert_eq!(loaded.recent().iter().count(), 1);

    fs::remove_dir_all(root).expect("cleanup");
}
