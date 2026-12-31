# Workspace

Workspace là màn hình nghiệp vụ chính, triển khai sau khi domain model, app shell, Settings và History đã ổn định.

## Khu vực giao diện

- Title bar với Drop or Upload, model selector và Run OCR.
- Sidebar navigation.
- Canvas preview tài liệu.
- Output panel kết quả OCR.
- Splitter để thay đổi tỷ lệ preview/output.

## State

```text
WorkspaceView
├── documents: ResourceState<Vec<DocumentSummary>>
├── selected_document_id
├── selected_page_id
├── preview: PreviewState
├── output: OutputState
├── selected_model_id
├── active_job: Option<OcrJobId>
└── editor: EditorState
```

`PreviewState` và `OutputState` có owner rõ ràng; không để Canvas và Output cùng sửa một state không có contract.

## Import tài liệu

MVP:

- Chọn file từ dialog.
- Kéo thả file.
- Kiểm tra extension, kích thước và khả năng đọc.
- Tạo `Document` và danh sách page.

Cần xử lý:

- File hỏng.
- PDF có mật khẩu.
- PDF nhiều trang.
- PDF có sẵn text.
- File rỗng hoặc quá lớn.
- File trùng.
- Path không hợp lệ hoặc không có quyền đọc.

Import trả trạng thái rõ ràng và không làm crash app.

## Preview

- Hiển thị page hiện tại.
- Chuyển page trước/sau.
- Zoom in/out và fit to page/width.
- Pan.
- Rotate.
- Hiển thị vùng OCR bằng bounding box.
- Highlight field được chọn từ Output.

Page selection lưu theo `PageId`, không dùng index làm identity.

## Tiền xử lý ảnh

Các bước có thể bật theo tài liệu:

- Auto rotate.
- Deskew.
- Crop.
- Khử nhiễu.
- Tăng tương phản.
- Xử lý ảnh bị lóa hoặc DPI thấp.

Tiền xử lý phải giữ reference ảnh gốc để người dùng có thể so sánh hoặc khôi phục.

## Model và chạy OCR

Model selector chọn `ModelId`, không truyền text label vào worker.

Luồng cơ bản:

```text
Idle
→ Queued
→ Running(progress)
→ Completed(OcrResult)
```

Đường lỗi:

```text
Running → Failed(error)
Running → Cancelled
```

- Run OCR chạy ngoài `render`.
- Giữ result cũ trong lúc chạy lại nếu phù hợp.
- Cancel phải cập nhật trạng thái và giải phóng task.
- Retry tạo revision/job phù hợp, không ghi đè job cũ một cách mơ hồ.
- Kết quả stale bị bỏ qua bằng `document_id + revision`.

## Output cơ bản

- Hiển thị raw text.
- Hiển thị fields đã trích xuất.
- Hiển thị confidence.
- Hiển thị trạng thái cần review.
- Liên kết field với page/bounding box.
- Hiển thị empty, loading và failed state.

## Test

- Import file hợp lệ và từ chối file không hợp lệ.
- Chuyển page và giữ selection theo PageId.
- Zoom/rotate không làm mất selected document.
- Run, cancel, retry OCR.
- Kết quả cũ không bị result stale ghi đè.
- Loading giữ dữ liệu cũ theo quy định.
- Lỗi OCR hiển thị trên UI, không chỉ ghi log.