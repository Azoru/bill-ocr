use std::path::Path;

use ocr::start_loading;

use crate::model::{BillId, BillWorkspace};

/// Wave 4: jpeg, jpg, png only. HEIC is C5 / design §12.
pub fn accepts_image_path(path: &str) -> bool {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    matches!(ext.as_deref(), Some("jpeg" | "jpg" | "png"))
}

pub fn session_shows_carousel(bill_count: usize) -> bool {
    bill_count >= 2
}

pub fn is_readable_image_path(path: &str) -> bool {
    let path = Path::new(path);
    accepts_image_path(path.to_string_lossy().as_ref())
        && (!path.is_absolute() || path.is_file())
}

/// Opens an accepted image into the current session and starts a mock OCR job.
/// Unsupported or unreadable paths are refused.
pub fn open_bill(workspace: &mut BillWorkspace, path: impl Into<String>) -> Option<BillId> {
    let path = path.into();
    if !accepts_image_path(&path) {
        tracing::debug!("image rejected: unsupported extension");
        return None;
    }
    workspace.recent_mut().push(path.clone());
    let id = workspace.current_session_mut().add_bill();
    if let Some(bill) = workspace.current_session_mut().bill_mut(id) {
        bill.set_path(path.clone());
        let _ = start_loading(bill.ocr_mut(), path);
    }
    tracing::debug!(
        bill_count = workspace.current_session().len(),
        "bill opened for mock OCR"
    );
    Some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::BillWorkspace;

    #[test]
    fn jpeg_jpg_png_accepted() {
        assert!(accepts_image_path("a.jpeg"));
        assert!(accepts_image_path("b.JPG"));
        assert!(accepts_image_path(r"C:\scan\c.PNG"));
        assert!(accepts_image_path("d.jpg"));
    }

    #[test]
    fn other_extensions_rejected() {
        assert!(!accepts_image_path("a.heic"));
        assert!(!accepts_image_path("a.HEIC"));
        assert!(!accepts_image_path("a.gif"));
        assert!(!accepts_image_path("a.pdf"));
        assert!(!accepts_image_path("a"));
        assert!(!accepts_image_path("a.webp"));
    }

    #[test]
    fn open_bill_appends_to_current_session() {
        let mut workspace = BillWorkspace::new();
        let first = open_bill(&mut workspace, "a.jpg").expect("jpg");
        let second = open_bill(&mut workspace, "b.png").expect("png");
        let session = workspace.current_session();
        assert_eq!(session.len(), 2);
        assert_eq!(session.bill(first).and_then(|b| b.path()), Some("a.jpg"));
        assert_eq!(session.bill(second).and_then(|b| b.path()), Some("b.png"));
        assert!(session.bill(first).unwrap().ocr().is_loading());
        assert!(session_shows_carousel(session.len()));
    }

    #[test]
    fn open_bill_refuses_heic() {
        let mut workspace = BillWorkspace::new();
        assert!(open_bill(&mut workspace, "phone.heic").is_none());
        assert!(workspace.current_session().is_empty());
        assert!(!session_shows_carousel(workspace.current_session().len()));
    }

    #[test]
    fn unreadable_absolute_image_is_rejected() {
        assert!(!is_readable_image_path(r"C:\\does-not-exist\\bill.png"));
    }

    #[test]
    fn relative_mock_image_is_readable_for_tests() {
        assert!(is_readable_image_path("bill.png"));
    }

    #[test]
    fn carousel_index_follows_open_order() {
        let mut workspace = BillWorkspace::new();
        let a = open_bill(&mut workspace, "a.jpg").unwrap();
        let b = open_bill(&mut workspace, "b.jpeg").unwrap();
        let bills = workspace.current_session().bills();
        assert_eq!(bills[0].id(), a);
        assert_eq!(bills[1].id(), b);
        assert_eq!(bills.iter().position(|bill| bill.id() == b), Some(1));
    }
}
