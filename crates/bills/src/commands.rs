//! Các chuyển trạng thái công khai cho OcrJob; mỗi command ủy quyền validation cho model. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::path::Path;

use ocr::start_loading;

use crate::attachment_store::{AttachmentError, AttachmentStore};
use crate::model::{BillId, BillWorkspace};

/// Enum `OpenBillError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `OpenBillError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub enum OpenBillError {
    UnsupportedImage,
    UnreadablePath,
    Attachment(AttachmentError),
    IdExhausted,
}

/// jpeg, jpg and png are currently supported by the local attachment pipeline.
pub fn accepts_image_path(path: &str) -> bool {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    matches!(ext.as_deref(), Some("jpeg" | "jpg" | "png"))
}

/// Hàm `is_readable_image_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `is_readable_image_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn is_readable_image_path(path: &str) -> bool {
    let path = Path::new(path);
    let windows_absolute = path
        .to_string_lossy()
        .as_bytes()
        .get(1)
        .is_some_and(|separator| *separator == b':');
    accepts_image_path(path.to_string_lossy().as_ref())
        && (!path.is_absolute() && !windows_absolute || path.is_file())
}

/// Hàm `try_open_bill` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `try_open_bill` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn try_open_bill(
    workspace: &mut BillWorkspace,
    path: impl Into<String>,
) -> Result<BillId, OpenBillError> {
    let path = path.into();
    if !accepts_image_path(&path) {
        return Err(OpenBillError::UnsupportedImage);
    }
    let source = Path::new(&path);
    let (stored_path, display_name) = if source.is_file() {
        let store = AttachmentStore::default_store().map_err(OpenBillError::Attachment)?;
        let key = store
            .store_file(source)
            .map_err(OpenBillError::Attachment)?;
        let display_name = source
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(&path)
            .to_owned();
        (key, display_name)
    } else if source.is_absolute() {
        return Err(OpenBillError::UnreadablePath);
    } else {
        // Relative paths are retained for deterministic mock/history fixtures. OS-selected paths
        // are absolute and always pass through the managed attachment store above.
        let display_name = source
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(&path)
            .to_owned();
        (path.clone(), display_name)
    };

    let id = workspace
        .current_session_mut()
        .add_bill()
        .map_err(|_| OpenBillError::IdExhausted)?;
    let bill = workspace
        .current_session_mut()
        .bill_mut(id)
        .ok_or(OpenBillError::IdExhausted)?;
    bill.set_path(stored_path.clone());
    bill.set_display_name(display_name);
    start_loading(bill.ocr_mut(), stored_path).map_err(|_| OpenBillError::IdExhausted)?;
    workspace.recent_mut().push(path);
    Ok(id)
}

/// Opens an accepted image. The legacy optional result is retained at this public boundary.
pub fn open_bill(workspace: &mut BillWorkspace, path: impl Into<String>) -> Option<BillId> {
    match try_open_bill(workspace, path) {
        Ok(id) => Some(id),
        Err(error) => {
            tracing::debug!(?error, "image rejected");
            None
        }
    }
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::model::BillWorkspace;

    // Hàm `jpeg_jpg_png_accepted` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `jpeg_jpg_png_accepted` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn jpeg_jpg_png_accepted() {
        assert!(accepts_image_path("a.jpeg"));
        assert!(accepts_image_path("b.JPG"));
        assert!(accepts_image_path(r"C:\scan\c.PNG"));
        assert!(accepts_image_path("d.jpg"));
    }

    // Hàm `other_extensions_rejected` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `other_extensions_rejected` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn other_extensions_rejected() {
        assert!(!accepts_image_path("a.heic"));
        assert!(!accepts_image_path("a.HEIC"));
        assert!(!accepts_image_path("a.gif"));
        assert!(!accepts_image_path("a.pdf"));
        assert!(!accepts_image_path("a"));
        assert!(!accepts_image_path("a.webp"));
    }

    // Hàm `open_bill_appends_to_current_session` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open_bill_appends_to_current_session` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
    }

    // Hàm `open_bill_refuses_heic` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open_bill_refuses_heic` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn open_bill_refuses_heic() {
        let mut workspace = BillWorkspace::new();
        assert!(open_bill(&mut workspace, "phone.heic").is_none());
        assert!(workspace.current_session().is_empty());
    }

    // Hàm `unreadable_absolute_image_is_rejected` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `unreadable_absolute_image_is_rejected` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn unreadable_absolute_image_is_rejected() {
        assert!(!is_readable_image_path(r"C:\\does-not-exist\\bill.png"));
    }

    // Hàm `relative_mock_image_is_readable_for_tests` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `relative_mock_image_is_readable_for_tests` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn relative_mock_image_is_readable_for_tests() {
        assert!(is_readable_image_path("bill.png"));
    }

    // Hàm `bill_ids_follow_open_order` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `bill_ids_follow_open_order` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn bill_ids_follow_open_order() {
        let mut workspace = BillWorkspace::new();
        let a = open_bill(&mut workspace, "a.jpg").unwrap();
        let b = open_bill(&mut workspace, "b.jpeg").unwrap();
        let bills = workspace.current_session().bills();
        assert_eq!(bills[0].id(), a);
        assert_eq!(bills[1].id(), b);
        assert_eq!(bills.iter().position(|bill| bill.id() == b), Some(1));
    }

    // Hàm `try_open_bill_copies_existing_image_to_managed_root` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `try_open_bill_copies_existing_image_to_managed_root` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn try_open_bill_copies_existing_image_to_managed_root() {
        let root = std::env::temp_dir().join(format!("bill-ocr-open-{}", std::process::id()));
        fs::create_dir_all(&root).expect("test root");
        let source = root.join("receipt.jpg");
        fs::write(&source, b"image bytes").expect("source image");

        let mut workspace = BillWorkspace::new();
        let id = try_open_bill(&mut workspace, source.to_string_lossy().into_owned())
            .expect("open image");
        let bill = workspace.current_session().bill(id).expect("opened bill");
        let key = bill.path().expect("managed object key");
        let store = AttachmentStore::default_store().expect("managed store");

        assert!(!Path::new(key).is_absolute());
        assert!(store.stored_path(key).is_file());
        assert_eq!(bill.display_name(), Some("receipt.jpg"));

        store.remove(key).expect("remove managed object");
        fs::remove_dir_all(root).expect("cleanup");
    }
}
