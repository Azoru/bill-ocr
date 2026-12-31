# OCR result và editor

Đây là lớp nghiệp vụ sau khi Workspace đã chạy OCR ổn định.

## Nguyên tắc dữ liệu

Mỗi giá trị OCR cần phân biệt:

```text
raw_value       // đúng dữ liệu engine đọc được
normalized_value // giá trị đã chuẩn hóa để dùng nghiệp vụ
confidence
bounding_box
review_state
```

Không ghi đè raw value bằng normalized value. Khi không chắc chắn, để rỗng hoặc đánh dấu `NeedsReview`.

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

Chỉnh sửa phải tạo draft trước khi lưu result chính thức nếu persistence cần versioning.

## Table editor

- Sửa giá trị cell.
- Thêm/xóa row.
- Thêm/xóa column nếu schema cho phép.
- Giữ thứ tự row ổn định.
- Giữ raw và normalized value cho cell.
- Hiển thị ô gộp hoặc ô thiếu một cách rõ ràng.

Không lấy row index làm ID nếu bảng có thể sắp xếp hoặc chỉnh sửa.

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

- Raw và normalized value tồn tại độc lập.
- Edit field cập nhật draft và dirty state.
- Undo/redo khôi phục đúng dữ liệu.
- Validation phát hiện tổng không khớp.
- Field confidence thấp chuyển NeedsReview.
- Click field và highlight dùng đúng PageId/FieldId.
- Ô thiếu dữ liệu không bị lấp bằng giá trị đoán.