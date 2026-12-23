use crate::history::{
    HistoryLayout, filter_sessions_by_name, last_committed_ocr_text, seed_history_mock,
    session_display_name, session_ocr_is_loading,
};
use crate::model::BillWorkspace;

#[test]
fn default_layout_is_list() {
    assert_eq!(HistoryLayout::default(), HistoryLayout::List);
}

#[test]
fn three_layouts_are_distinct() {
    assert_ne!(HistoryLayout::List, HistoryLayout::Details);
    assert_ne!(HistoryLayout::Details, HistoryLayout::LargeIcon);
    assert_ne!(HistoryLayout::List, HistoryLayout::LargeIcon);
}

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
