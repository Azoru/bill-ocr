fn main() {
    // Chỉ chạy khi target OS là Windows
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../assets/icon.ico");
        // (Tùy chọn) Thêm thông tin metadata hiển thị trong Properties của file .exe
        res.set("ProductName", "BillOCR");
        res.set("FileDescription", "Utility App for OCR bill, receipts and forms");
        res.compile().expect("Không thể biên dịch tài nguyên Windows (.ico)");
    }
}