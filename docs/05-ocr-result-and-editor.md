# OCR result và editor

Đây là lớp nghiệp vụ sau khi Workspace đã chạy OCR ổn định.

## Nguyên tắc dữ liệu

Giá trị OCR được giữ trực tiếp trong `value`. Kiểu value phụ thuộc vào model:

```text
ExtractedField.value: string
TableCell.value: string | integer
confidence
bounding_box
review_state
```

Quy tắc primitive này chỉ áp dụng cho OCR value, không áp dụng cho metadata như tọa độ, span hoặc confidence. Khi không chắc chắn, để rỗng hoặc đánh dấu `NeedsReview`; không tự tạo giá trị chuẩn hóa trong model hiện tại.

## Field editor

Người dùng có thể:

- Sửa field.
- Đánh dấu verified.
- Đánh dấu cần review.
- Khôi phục raw value.
- Sửa kiểu dữ liệu nếu validation cho phép.
- Chọn field tương ứng trên preview.

Field state đề xuất:

```text
Unedited | Edited | Verified | NeedsReview | Invalid
```

Chỉnh sửa phải tạo draft trước khi lưu result chính thức nếu persistence cần versioning. `CanonicalOcrResult` thuộc `OcrResultStore`; `EditorState` chỉ giữ draft, undo/redo và baseline reference trong `WorkspaceView`. Editor không mutate latest result trực tiếp.

## Table editor

- Sửa giá trị cell.
- Thêm/xóa row.
- Thêm/xóa column nếu schema cho phép.
- Giữ thứ tự row ổn định.
- Giữ một `value: string | integer` cho mỗi cell.
- Hiển thị ô gộp bằng `row_span` và `column_span`.
- Một cell chỉ có một bounding box và thuộc một page.
- Cell không được vượt qua page boundary.
- `row_type` chỉ gồm `Header` và `Data`.

`row_index` và `column_index` là vị trí trong bảng, không phải stable business ID. Nếu sau này hỗ trợ reorder hoặc chỉnh sửa cấu trúc bảng phức tạp, cần bổ sung identity riêng.

## Validation nghiệp vụ

Các kiểm tra hóa đơn có thể gồm:

- Tổng dòng khớp subtotal.
- Thuế khớp quy tắc được cấu hình.
- Tổng thanh toán khớp subtotal + thuế + phí/giảm giá.
- Ngày hợp lệ và đúng quy ước ngày/tháng.
- Currency được nhận diện.
- Mã số thuế đúng format.
- Số lượng, đơn giá và thành tiền không bất thường.
- Phát hiện hóa đơn trùng.

Validation trả warning/error có field reference; không tự sửa giá trị để làm validation pass.

## Save và event flow

```text
WorkspaceView
    → SaveResultDraft { base_result_id, document_id, draft }
    → OcrResultStore kiểm tra base result/revision
    → save thành công: tạo result version mới
    → phát OcrResultSaved
    → HistoryStore cập nhật projection
    → editor nhận baseline mới và clear dirty
    → save thất bại: phát OcrResultSaveFailed, giữ draft và result cũ
```

`WorkspaceView` đọc result từ `OcrResultStore` và subscribe vào thay đổi của store. Nó không truyền result qua `HistoryView` hoặc tự cập nhật `HistoryStore`.

## Undo/redo

Editor state đề xuất:

```text
EditorState
├── base_result_id
├── draft_changes
├── undo_stack
├── redo_stack
└── dirty
```

Mỗi command chỉnh sửa cần reversible. Undo/redo không được làm mất raw result.

## Highlight và đồng bộ preview

- Chọn field trong Output highlight bounding box trên page.
- Click bounding box chọn field tương ứng.
- Nếu field không có vị trí, hiển thị trạng thái không có location thay vì đoán.
- Khi chuyển page, chỉ hiển thị location thuộc page đó.

## Test

- Field giữ `value: string`; cell giữ `value: string | integer`.
- Edit field cập nhật draft và dirty state.
- Undo/redo khôi phục đúng dữ liệu.
- Validation phát hiện tổng không khớp.
- Field confidence thấp chuyển NeedsReview.
- Click field và highlight dùng đúng PageId/FieldId.
- Ô thiếu dữ liệu không bị lấp bằng giá trị đoán.