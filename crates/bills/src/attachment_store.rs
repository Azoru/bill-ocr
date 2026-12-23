//! Lưu bản sao ảnh hóa đơn vào thư mục quản lý và cung cấp key ổn định để đọc/xóa. Crate liên quan: `bills`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use object_store::ObjectStoreExt;
use object_store::local::LocalFileSystem;
use object_store::path::Path as ObjectPath;

use crate::commands::accepts_image_path;

/// Enum `AttachmentError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `AttachmentError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub enum AttachmentError {
    InvalidPath,
    UnsupportedImage,
    Read(io::Error),
    Store(object_store::Error),
    Runtime(io::Error),
}

// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<io::Error> for AttachmentError {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(error: io::Error) -> Self {
        Self::Read(error)
    }
}

// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<object_store::Error> for AttachmentError {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(error: object_store::Error) -> Self {
        Self::Store(error)
    }
}

/// Kiểu `AttachmentStore` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `AttachmentStore` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub struct AttachmentStore {
    root: PathBuf,
    store: LocalFileSystem,
}

// Khối `impl` liên kết hành vi của `AttachmentStore` với các trait hoặc method được khai báo bên trong.
impl AttachmentStore {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(root: PathBuf) -> Result<Self, AttachmentError> {
        fs::create_dir_all(&root).map_err(AttachmentError::Read)?;
        let store = LocalFileSystem::new_with_prefix(&root)
            .map_err(|error| AttachmentError::Runtime(io::Error::other(error.to_string())))?;
        Ok(Self { root, store })
    }

    /// Hàm `managed_root` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `managed_root` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn managed_root() -> PathBuf {
        let base = if cfg!(debug_assertions) {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        } else {
            std::env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."))
        };
        base.join("data").join("images")
    }

    /// Hàm `default_store` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `default_store` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn default_store() -> Result<Self, AttachmentError> {
        Self::new(Self::managed_root())
    }

    /// Hàm `root` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `root` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Hàm `stored_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `stored_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn stored_path(&self, key: &str) -> PathBuf {
        self.root.join(key)
    }

    /// Hàm `store_file` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `store_file` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn store_file(&self, source: &Path) -> Result<String, AttachmentError> {
        if !source.is_file() {
            return Err(AttachmentError::InvalidPath);
        }
        let source_name = source
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or(AttachmentError::InvalidPath)?;
        if !accepts_image_path(source_name) {
            return Err(AttachmentError::UnsupportedImage);
        }
        let bytes = fs::read(source).map_err(AttachmentError::Read)?;
        let extension = source
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("img")
            .to_ascii_lowercase();
        let key = format!("attachment-{:016x}.{extension}", stable_hash(&bytes));
        let location = ObjectPath::from(key.as_str());
        let payload = object_store::PutPayload::from(bytes);
        run_async(self.store.put(&location, payload))?.map_err(AttachmentError::from)?;
        Ok(key)
    }

    /// Hàm `remove` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `remove` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn remove(&self, key: &str) -> Result<(), AttachmentError> {
        if key.is_empty() {
            return Ok(());
        }
        run_async(self.store.delete(&ObjectPath::from(key)))?
            .map(|_| ())
            .map_err(AttachmentError::from)
    }
}

// Hàm `stable_hash` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `stable_hash` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn stable_hash(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

// Hàm `run_async` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `run_async` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn run_async<F, T>(future: F) -> Result<T, io::Error>
where
    F: std::future::Future<Output = T>,
{
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(io::Error::other)
        .map(|runtime| runtime.block_on(future))
}
