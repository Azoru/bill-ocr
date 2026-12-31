# Domain model và entity/state

Đây là tài liệu nền tảng. Cần chốt model và ownership trước khi triển khai thêm tính năng ở từng màn hình.

## 1. Boundary của ứng dụng

Ứng dụng nhận file hoặc ảnh chứng từ, tạo phiên xử lý, chạy OCR, cho phép người dùng kiểm tra/chỉnh sửa kết quả, rồi lưu và xuất dữ liệu. UI chỉ hiển thị state và phát command; nghiệp vụ xử lý file, OCR, parse, validate và persistence không nằm trong `render`.

## 2. Domain model đề xuất

### Document

Đại diện cho tài liệu nguồn được người dùng nhập.

```text
Document
├── DocumentId
├── source_path hoặc source_reference
├── original_name
├── file_type
├── file_size
├── page_count
├── created_at
└── pages: Vec<DocumentPage>
```

- `DocumentId` là ID ổn định, không lấy từ index hoặc tên file.
- Giữ tên file gốc; không ghi nội dung chứng từ vào log.
- `file_type` là enum, không phải chuỗi tự do.
- File nguồn có thể không còn tồn tại, nên trạng thái đó phải biểu diễn được.

### DocumentPage

Đại diện cho một trang trong document.

```text
DocumentPage
├── PageId
├── document_id
├── page_number
├── source_size
├── orientation
├── preview_reference
└── preprocessing_state
```

- `page_number` bắt đầu từ 1 ở biên hiển thị.
- `orientation` là enum cho hướng gốc và hướng đã chuẩn hóa.
- Preview lớn không giữ trực tiếp trong UI state nếu có thể dùng reference/cache.

### OcrModel

Mô tả model được dùng để xử lý.

```text
OcrModel
├── ModelId
├── name
├── version
├── supported_document_types
├── capabilities
└── availability
```

Model selector chỉ nhận `ModelId` hợp lệ; không truyền label UI làm định danh.

### OcrJob

Đại diện một lần chạy OCR.

```text
OcrJob
├── OcrJobId
├── document_id
├── model_id
├── status
├── progress
├── revision
├── started_at
├── completed_at
└── error
```

`status` đề xuất:

```text
Queued | Running | Completed | Failed | Cancelled
```

- `revision` tăng khi bắt đầu một lần chạy mới.
- Kết quả có revision cũ phải bị bỏ qua khi job mới đã được chọn.
- `error` là kiểu lỗi có thể hiển thị thông tin phục hồi, không chỉ là string log.

### OcrResult

Kết quả của một lần chạy OCR.

```text
OcrResult
├── OcrResultId
├── document_id
├── job_id
├── revision
├── raw_text
├── fields
├── tables
├── page_results
├── overall_confidence
└── created_at
```

Giữ `raw_text` nguyên bản. Giá trị chuẩn hóa nằm ở field hoặc cell tương ứng, không ghi đè dữ liệu gốc.

### ExtractedField

```text
ExtractedField
├── FieldId
├── field_kind
├── raw_value
├── normalized_value
├── page_id
├── bounding_box
├── confidence
└── review_state
```

`review_state` đề xuất:

```text
Unreviewed | NeedsReview | Verified | Invalid
```

- Tiền dùng decimal hoặc số nguyên theo đơn vị nhỏ nhất, không dùng `f32`/`f64`.
- Ngày, tiền tệ và loại field dùng type có giới hạn thay vì string tự do khi đã xác định.
- Field không đọc được để rỗng hoặc `NeedsReview`, không tự suy đoán.

### ExtractedTable

```text
ExtractedTable
├── TableId
├── page_range
├── columns
├── rows
└── confidence
```

Mỗi cell cần giữ raw value, normalized value, bounding box và confidence nếu OCR cung cấp được.

### HistoryEntry

```text
HistoryEntry
├── HistoryId
├── document_id
├── latest_job_id
├── document_type
├── status
├── processed_at
├── confidence
└── review_state
```

History là projection nhẹ để hiển thị danh sách; không nhân bản toàn bộ `OcrResult` vào mỗi row.

## 3. Entity và ownership trong GPUI

```text
AppView
├── NavigationState
├── SidebarState
├── active_screen
├── WorkspaceView entity
├── HistoryView entity
└── SettingsView entity

WorkspaceView
├── selected_document_id
├── document list/loading state
├── PreviewState
├── OutputState
├── active_ocr_job
└── EditorState

HistoryView
├── query
├── filter
├── sort
├── selected_history_id
└── history loading state

SettingsView
├── draft settings
├── saved settings snapshot
└── save state
```

### Quy tắc ownership

- `AppView` sở hữu lifecycle và navigation giữa các màn hình.
- `WorkspaceView` sở hữu selection, preview, OCR command và editor state của workspace.
- `HistoryView` sở hữu query, filter, sort và selection history.
- `SettingsView` sở hữu draft chưa lưu; service/settings store sở hữu cấu hình đã lưu.
- Component con nhận props hoặc callback/event, không sửa trực tiếp entity của parent.
- State dùng chung chỉ tạo khi có owner và contract rõ ràng; không tạo `Global AppState` để chứa mọi thứ.
- Entity giữ `Subscription` và `Task` cần cho lifecycle của chính entity.

## 4. State bất đồng bộ

Mọi resource đọc file, OCR, history hoặc persistence nên có state rõ ràng:

```text
Idle
Loading { previous: Option<T> }
Loaded(T)
Failed { previous: Option<T>, error: AppError }
Cancelled { previous: Option<T> }
```

Khi refresh, giữ dữ liệu cũ nếu phù hợp và hiển thị loading riêng. Callback async dùng weak entity, kiểm tra entity còn sống và kiểm tra revision trước khi cập nhật.

## 5. Event và command

Các event ngữ nghĩa chính:

```text
OpenDocument(DocumentId)
ImportFiles(Vec<FileReference>)
RunOcr { document_id, model_id }
CancelOcr(OcrJobId)
RetryOcr(OcrJobId)
OpenHistory(HistoryId)
DeleteHistory(HistoryId)
SettingsChanged(SettingsDraft)
SaveSettings
```

Tên event mô tả ý nghĩa nghiệp vụ, không gắn với chi tiết button hoặc layout.

## 6. Persistence boundary

Domain model không phụ thuộc trực tiếp vào JSON, SQLite hoặc implementation storage cụ thể. Tạo boundary repository/store sau khi model ổn định:

```text
DocumentStore
OcrJobStore
OcrResultStore
HistoryStore
SettingsStore
```

Mỗi store trả lỗi có kiểu rõ ràng. Migration phải được lên kế hoạch trước khi thay đổi định dạng dữ liệu đã lưu.

## 7. Thứ tự triển khai model

1. ID và enum trạng thái.
2. `Document` và `DocumentPage`.
3. `OcrModel`, `OcrJob` và progress.
4. `OcrResult`, field và table.
5. `HistoryEntry` projection.
6. State owner cho từng màn hình.
7. Repository/persistence.
8. OCR worker và revision handling.

## 8. Test nền tảng

- Enum không cho phép trạng thái không hợp lệ.
- Revision cũ không thể ghi đè result mới.
- Field giữ được raw value và normalized value độc lập.
- Tiền không dùng số thực nhị phân.
- Trạng thái loading/failed/cancelled giữ dữ liệu cũ đúng quy định.
- ID selection không thay đổi khi danh sách được lọc hoặc sắp xếp.