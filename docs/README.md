# Tài liệu sản phẩm và kiến trúc ứng dụng

Tài liệu này mô tả hướng phát triển ứng dụng scan và OCR hóa đơn, chứng từ. Thứ tự đọc và triển khai đi từ nền tảng đơn giản đến workflow nghiệp vụ phức tạp.

## Thứ tự triển khai

1. [Domain model và entity/state](00-domain-model-and-state.md)
2. [App shell và navigation](01-app-shell.md)
3. [Settings](02-settings.md)
4. [History](03-history.md)
5. [Workspace](04-workspace.md)
6. [OCR result và editor](05-ocr-result-and-editor.md)
7. [Export và persistence](06-export-and-persistence.md)
8. [Yêu cầu dùng chung](07-cross-cutting-requirements.md)
9. [Test cases](08-test-cases.md)

## Tài liệu giao diện và theme hiện có

- [Design system](design-system.md)
- [Breadcrumb](breadcrumb.md)
- [Theme mapping](theme-mapping.md)

## JSON Schema contracts

Các schema interchange version `v1`, theo JSON Schema Draft 2020-12:

- [ProviderRawResponse](../schemas/provider-raw-response.v1.schema.json)
- [VLMExtractionResponse](../schemas/vlm-extraction-response.v1.schema.json)
- [CanonicalOcrResult](../schemas/canonical-ocr-result.v1.schema.json)

Các schema này dùng cho contract dữ liệu và structured output; không tạo schema cho UI-only state.

## Nguyên tắc chung

- Thiết kế domain model trước khi thêm state hoặc component UI.
- Mỗi state có owner hẹp nhất có thể; không gom toàn bộ ứng dụng vào một entity duy nhất.
- Dùng ID ổn định cho document, page, job, result và history entry; field dùng `field_name`, table row/column dùng vị trí trong bảng.
- Giữ raw OCR value; không tạo `normalized_value` trong model hiện tại.
- Dữ liệu không chắc chắn phải được đánh dấu cần kiểm tra, không tự đoán để lấp chỗ trống.
- OCR, parse file và persistence chạy ngoài `render` trên background executor phù hợp.
- Mọi trạng thái bất đồng bộ phải biểu diễn được idle, loading, loaded, failed và cancelled khi có thể hủy.
- Chứng từ có thể chứa dữ liệu cá nhân và tài chính; không đưa dữ liệu thật vào log, fixture hoặc dịch vụ ngoài khi chưa được phép.

Các type và state được đánh dấu **đề xuất** chưa phải API hoặc schema lưu trữ chính thức.