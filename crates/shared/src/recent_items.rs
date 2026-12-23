//! Danh sách đường dẫn gần đây, được workspace dùng để hiển thị hoặc truy vết item. Crate liên quan: `shared`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
#[derive(Clone, Debug, Default)]
pub struct RecentItem {
    pub path: String,
}

/// Kiểu `RecentItems` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `RecentItems` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, Default)]
pub struct RecentItems {
    items: Vec<RecentItem>,
}

// Khối `impl` liên kết hành vi của `RecentItems` với các trait hoặc method được khai báo bên trong.
impl RecentItems {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new() -> Self {
        Self::default()
    }

    /// Hàm `push` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `push` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn push(&mut self, path: impl Into<String>) {
        self.items.push(RecentItem { path: path.into() });
    }

    /// Hàm `iter` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `iter` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn iter(&self) -> impl Iterator<Item = &RecentItem> {
        self.items.iter()
    }
}
