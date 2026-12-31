# Export và persistence

Đây là nhóm tính năng phức tạp vì liên quan đến định dạng dữ liệu, phục hồi lỗi và dữ liệu nhạy cảm.

## Persistence boundary

Các store đề xuất:

```text
DocumentStore
OcrJobStore
OcrResultStore
HistoryStore
SettingsStore
```

UI không phụ thuộc trực tiếp vào format lưu. Store trả lỗi typed và không log raw document content. `ApplicationRuntime` giữ lifecycle các store/coordinator; view nhận capability handle và không truy cập implementation persistence trực tiếp.

## Ownership và event boundary

```text
ApplicationRuntime
├── SettingsStore: committed settings
├── OcrJobStore: job projection
├── OcrResultStore: canonical result và version
├── HistoryStore: history projection
└── ExportCoordinator: export task/state
```

`OcrCoordinator` giao canonical result cho `OcrResultStore` để revision-check trước khi phát `OcrJobCompleted`. `OcrResultStore` phát `OcrResultSaved` sau khi persistence thành công; `HistoryStore` cập nhật latest successful projection từ event đó. Nếu save thất bại, phát `OcrResultSaveFailed`, giữ result cũ và giữ draft trong view.

## Auto-save

Auto-save cần phân biệt:

- Lưu result sau OCR.
- Lưu draft sau chỉnh sửa.
- Lưu metadata/history projection.

Luồng đề xuất:

```text
Result ready
→ validate persistence input
→ Saving
→ Saved
└→ Failed(error, retryable)
```

Nếu lưu thất bại:

- Giữ dữ liệu trong memory.
- Hiển thị lỗi phục hồi được.
- Cho phép retry.
- Không xóa result cũ nếu result mới chưa được lưu thành công.

## Versioning

Result và editor nên có version hoặc revision:

- `base_result_id` xác định result nguồn của draft.
- Save tạo version mới hoặc cập nhật theo policy đã chọn.
- History trỏ đến latest successful result.
- Job cũ không được ghi đè result mới.

Schema lưu trữ chưa được khóa; cần quyết định giữa file-based, SQLite hoặc lựa chọn khác trước khi migration.

## Export formats

Các format có thể hỗ trợ:

- JSON: dùng `CanonicalOcrResult` để giữ raw value, confidence, bounding box và metadata.
- CSV: phù hợp bảng phẳng, phải quy định cách xử lý nhiều bảng/trang.
- XLSX: giữ sheet/table theo cấu trúc đã định nghĩa.
- TXT: xuất raw text.
- PDF: bản gốc hoặc bản có text layer tùy pipeline.
- Image/annotation: ảnh kèm vùng OCR, chỉ xuất khi người dùng yêu cầu.

Mỗi exporter cần:

- Schema version.
- Encoding rõ ràng.
- Xử lý field rỗng.
- Giữ dấu tiếng Việt.
- Bảo toàn số tiền theo decimal/string an toàn.
- Báo lỗi file không ghi được.

## Cache và phục hồi

- Cache preview có lifecycle và giới hạn kích thước.
- File tạm phải được xóa theo policy.
- Job đang chạy khi app đóng cần được đánh dấu cancelled hoặc resumable theo khả năng engine.
- Startup recovery không tự động gửi lại chứng từ ra dịch vụ ngoài.
- Không giữ dữ liệu nhạy cảm trong log debug.

## Xóa dữ liệu

Cần phân biệt:

- Xóa history projection.
- Xóa OCR result.
- Xóa file nguồn.
- Xóa cache.
- Xóa toàn bộ application data.

Mỗi thao tác phải có scope và confirmation rõ ràng.

## Test

- Save success và retry khi failure.
- Không ghi đè result cũ khi save mới thất bại.
- Export giữ đúng raw OCR value.
- Export Unicode và integer không sai giá trị.
- File output không bị ghi dở mà không có trạng thái lỗi.
- Recovery không tạo job trùng hoặc nhận stale result.
- Xóa đúng scope đã chọn.