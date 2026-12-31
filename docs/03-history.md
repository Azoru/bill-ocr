# History

History là màn hình tra cứu các phiên xử lý đã có, phức tạp hơn Settings nhưng chưa cần workflow OCR trực tiếp.

## Nguồn dữ liệu

UI hiển thị projection `HistoryEntry` từ application-scoped `HistoryStore`, không tải toàn bộ OCR result vào mọi row. `HistoryView` subscribe vào `HistoryStore` để nhận projection đã cập nhật; không subscribe trực tiếp vào `OcrCoordinator` để tự tạo hoặc sửa history entry.

```text
HistoryEntry
├── HistoryId
├── document_id
├── original_name
├── document_type
├── status
├── processed_at
├── confidence
└── review_state
```

Các status cơ bản:

```text
Queued | Running | Completed | Failed | Cancelled | NeedsReview
```

## State

```text
HistoryView
├── entries: ResourceState<Vec<HistoryEntry>> (projection read)
├── query
├── filter
├── sort
├── selected_history_id: Option<HistoryId>
└── pending_delete: Option<HistoryId>

HistoryStore (application-scoped)
├── HistoryEntry projection
├── load/delete state
└── subscription vào application events
```

Selection, query, filter và sort là state riêng của `HistoryView`; projection canonical thuộc `HistoryStore`. Selection lưu theo `HistoryId`, không theo vị trí trong danh sách.

## Search, filter và sort

### Search

- Tìm theo tên file và metadata được phép hiển thị.
- Không phân biệt hoa thường.
- Query rỗng hiển thị danh sách hiện có.
- Query không khớp hiển thị empty state riêng.

### Filter

MVP:

- All documents.
- Completed.
- Failed.

Mở rộng:

- Running/Queued.
- Needs review.
- Document type.
- Khoảng thời gian.
- Confidence thấp.

### Sort

- Mới nhất/cũ nhất.
- Tên file.
- Status.
- Confidence.

Filter/sort phải ổn định khi dữ liệu refresh; selection không được trỏ nhầm sang row khác.

## Thao tác

- Mở lại document trong Workspace.
- Xem OCR result mới nhất.
- Retry job thất bại.
- Chạy lại với model khác.
- Xóa một entry.
- Xóa nhiều entry.
- Clear History.
- Export lại result.

Xóa dữ liệu không thể hoàn tác cần confirmation rõ ràng. Không dùng confirmation cho thao tác ít rủi ro có thể undo.

## Trạng thái UI

- Loading: hiển thị progress nhưng giữ danh sách cũ nếu refresh.
- Loaded: hiển thị table/list.
- Empty: chưa có history.
- No result: query/filter không khớp.
- Failed: lỗi tải history, có retry.
- Deleting: disable đúng row hoặc command đang xử lý.

Danh sách dài phải virtualize; không render toàn bộ dữ liệu vào một frame.

## Clear History

`Clear History` cần xác định rõ:

- Xóa projection history hay cả document/result/cache.
- Có recycle bin/undo hay không.
- Có lọc theo hiện tại hay luôn xóa tất cả.
- Khi lỗi một phần, hiển thị entry nào chưa xóa.

Không được xóa file nguồn chỉ vì xóa history nếu sản phẩm chưa định nghĩa rõ hành vi đó.

## Event và dependency

```text
OcrCoordinator
    → ApplicationEventHub
    → HistoryStore upsert/delete HistoryEntry projection
    → HistoryView nhận thay đổi từ HistoryStore
```

`HistoryView` nhận `HistoryReader`, `HistoryCommands`, `DocumentReader`, `OcrCommands`, `OcrResultReader`, `ExportCommands` và navigation callback. Nó không nhận `WorkspaceView`, `SettingsView` hoặc quyền truy cập nội bộ của `OcrCoordinator`.

Retry, cancel và chạy lại với model khác đều gửi command tới `OcrCoordinator`; History không tự tạo `OcrJob` và không tự gọi provider.

## Test

- Query phân biệt đúng/không phân biệt hoa thường theo spec.
- Filter All/Completed/Failed.
- Empty và no-result state.
- Selection giữ đúng HistoryId sau sort/filter.
- Retry phát đúng OcrJob command.
- Delete cần xác nhận khi thao tác không thể hoàn tác.
- Loading/error không làm mất dữ liệu cũ ngoài chủ ý.