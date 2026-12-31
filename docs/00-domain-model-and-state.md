# Domain model và entity/state

Đây là tài liệu nền tảng. Cần chốt model và ownership trước khi triển khai thêm state hoặc component UI.

## 1. Boundary của ứng dụng

Ứng dụng nhận file hoặc ảnh chứng từ, tạo phiên xử lý, gửi nội dung đến cloud model, nhận structured output, chuẩn hóa về canonical OCR result, cho phép người dùng kiểm tra/chỉnh sửa rồi lưu và xuất dữ liệu.

UI chỉ hiển thị state và phát command. Registry provider, credential, xử lý file, gọi model, parse response và persistence không nằm trong `render`.

## 2. Domain model

### Document

Đại diện tài liệu nguồn được người dùng nhập.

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

- `DocumentId` là định danh ổn định, không lấy từ index hoặc tên file.
- Giữ tên file gốc nhưng không ghi raw content vào log.
- `file_type` là enum, không phải chuỗi tự do.
- File nguồn có thể không còn tồn tại; trạng thái đó phải biểu diễn được.

### DocumentPage

```text
DocumentPage
├── PageId
├── document_id
├── page_number
├── source_size: { width, height }
├── orientation
├── preview_reference
└── preprocessing_state
```

- `page_number` bắt đầu từ 1 ở biên hiển thị.
- `source_size` xác định hệ tọa độ pixel của bounding box.
- `orientation` là enum cho hướng gốc và hướng sau tiền xử lý.
- Preview lớn dùng reference/cache thay vì giữ trực tiếp trong UI state.

### Provider

`Provider` là registry định danh cho cloud model provider. Phiên bản hiện tại chỉ hỗ trợ cloud provider.

```text
Provider
├── ProviderId
├── name
├── base_url
└── models: Vec<OcrModel>
```

- Một provider có thể có nhiều model.
- Một provider chỉ có một `base_url`.
- `base_url` là endpoint gốc; path cụ thể của request thuộc adapter/provider client.
- Provider không chứa API key, credential hoặc secret.
- Credential/API key được quản lý riêng trong Settings bằng thư viện `keyring` `4.2.0`.
- Không log credential, API key hoặc raw response chứa secret.

### OcrModel

```text
OcrModel
├── ModelId
├── provider_id: ProviderId
├── name
├── version
└── capabilities
```

`provider_id` liên kết model với provider registry. Model selector chỉ nhận `ModelId` hợp lệ, không dùng label UI làm định danh.

`capabilities` có thể mô tả vision input, structured output, bounding box và giới hạn context; đây là metadata registry, không phải credential.

### OcrJob

Đại diện một lần chạy OCR trong runtime và history xử lý.

```text
OcrJob
├── OcrJobId
├── document_id
├── status
├── progress
├── revision
├── started_at
├── completed_at
└── error
```

`OcrJob` và `OcrResult` **không lưu provider/model đã sử dụng** theo quyết định hiện tại. Model được chọn ở command/configuration boundary trước khi chạy, nhưng không được snapshot trong hai model này.

`status`:

```text
Queued | Running | Completed | Failed | Cancelled
```

- `revision` tăng khi bắt đầu một lần chạy mới.
- Kết quả có revision cũ phải bị bỏ qua khi job mới đã được chọn.
- `error` là kiểu lỗi có thông tin phục hồi, không chỉ là string log.

### ExtractedField

Field ngoài table có value dạng string, không dùng cùng mô hình value với `TableCell`.

```text
ExtractedField
├── field_name
├── value: string
├── page_number
├── bounding_box: Option<BoundingBox>
└── confidence: Option<Confidence>
```

- `field_name` là tên semantic của field.
- `value` giữ text OCR, kể cả khi text biểu diễn số hoặc tiền.
- `bounding_box` và `confidence` optional vì không phải provider/model nào cũng cung cấp.
- Không có `normalized_value` ở model hiện tại.
- Field không đọc được để rỗng hoặc đánh dấu ở layer phù hợp; không tự suy đoán.

### BoundingBox và Confidence

```text
BoundingBox
├── x: integer
├── y: integer
├── width: integer
└── height: integer
```

Bounding box dùng pixel tương đối với page chứa item. Một field hoặc cell có tối đa một bounding box.

```text
Confidence = number trong khoảng 0..=1
```

Confidence là optional ở output VLM và canonical result. Không có confidence không được hiểu là `0`.

### ExtractedTable

Cột là động theo từng bảng. `column_index` và `row_index` chỉ là vị trí trong bảng, không phải stable business ID.

```text
ExtractedTable
├── table_index
├── page_numbers: Vec<integer>
├── header_row_count
├── repeated_header_row_count
├── bounding_box: Option<BoundingBox>
├── confidence: Option<Confidence>
├── columns: Vec<TableColumn>
└── rows: Vec<TableRow>
```

`page_numbers` cho phép một bảng kéo dài qua nhiều page. Header lặp lại ở page sau được biểu diễn bằng `repeated_header_row_count` và các row có `row_type = Header`.

```text
TableColumn
├── column_index
├── label: Option<string>
└── data_type: Option<string>
```

```text
TableRow
├── row_index
├── row_type: Header | Data
├── page_number
├── bounding_box: Option<BoundingBox>
├── confidence: Option<Confidence>
└── cells: Vec<TableCell>
```

```text
TableCell
├── row_index
├── column_index
├── value: string | integer
├── page_number
├── bounding_box: Option<BoundingBox>
├── row_span
├── column_span
└── confidence: Option<Confidence>
```

Quy tắc table:

- `TableCell` chứa đúng một đoạn text hoặc integer.
- Một cell có tối đa một bounding box.
- `row_span` hỗ trợ merge dọc; `column_span` hỗ trợ merge ngang.
- `row_type` chỉ gồm `Header` và `Data`.
- Một cell chỉ thuộc một `page_number` và không được vượt qua page boundary.
- Không có model riêng cho table header hoặc table footer.
- Không đồng thời bảo toàn cấu trúc vật lý OCR và một cấu trúc nghiệp vụ đã normalize.
- `string | integer` chỉ áp dụng cho `TableCell.value`; metadata vẫn dùng kiểu riêng.

### CanonicalOcrResult

```text
CanonicalOcrResult
├── result_id
├── document_id
├── job_id
├── revision
├── raw_text
├── fields: Vec<ExtractedField>
├── tables: Vec<ExtractedTable>
├── page_results
├── overall_confidence: Option<Confidence>
├── warnings
└── created_at
```

Canonical result không chứa `provider_id` hoặc `model_id` theo quyết định hiện tại. Nó là contract provider-neutral dùng cho UI, history, export và persistence.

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

History là projection nhẹ để hiển thị danh sách; không nhân bản toàn bộ `CanonicalOcrResult` vào mỗi row.

## 3. Response contracts và JSON Schema

Chỉ các domain model có serialization/interchange mới có JSON Schema. UI-only state như `HistoryFilter`, `PreviewState`, `SidebarState` và GPUI entity nội bộ không có schema interchange.

Các contract dùng JSON Schema Draft 2020-12, version `v1`:

```text
ProviderRawResponse
        ↓ adapter
VLMExtractionResponse
        ↓ normalizer
CanonicalOcrResult
```

### ProviderRawResponse

Envelope provider-neutral cho response raw từ cloud provider:

```text
ProviderRawResponse
├── provider_request_id: Option<string>
├── content: Option<string>
├── structured_output: Option<object>
├── usage: Option<object>
└── provider_metadata: Option<object>
```

Tất cả field là optional vì mỗi cloud provider có response khác nhau. `provider_metadata` là object mở cho metadata riêng của provider; không được dùng để chứa credential/API key.

### VLMExtractionResponse

Structured output được yêu cầu từ VLM:

```text
VLMExtractionResponse
├── raw_text: Option<string>
├── fields: Vec<ExtractedField>
└── tables: Vec<ExtractedTable>
```

- Field value là `string`.
- Table cell value là `string | integer`.
- `bounding_box` và `confidence` optional ở field, cell, row và table.
- Schema chung, không chia theo loại chứng từ.

### Schema validation

JSON Schema chỉ kiểm tra cấu trúc, kiểu dữ liệu, required fields và enum. Hiện tại chưa triển khai domain/business validator.

Một số ràng buộc hình học, ví dụ kiểm tra `row_span`/`column_span` không vượt số row/column hoặc xác minh cell nằm trong đúng page bounds, cần validator riêng trong tương lai; JSON Schema v1 chỉ biểu diễn contract và các giới hạn cục bộ.

## 4. Phạm vi state và nguyên tắc ownership trong GPUI

Thiết kế state bắt đầu từ use case, không bắt đầu bằng việc gom mọi field vào một `AppState`. Mỗi state phải có một owner duy nhất, scope rõ ràng và boundary đọc/ghi cụ thể.

### 4.1. Bốn scope của state

#### Global state

State được đăng ký ở GPUI `App` và có thể được nhiều view đọc qua context. Chỉ dùng cho dependency thực sự gắn với runtime của GPUI, không dùng như kho chứa toàn bộ application state.

Hiện tại chỉ có:

```text
Global<ThemeSettings>
├── embedded light/dark theme config
├── theme preference
└── active resolved ThemeMode
```

`ThemeSettings` tồn tại ở Global vì theme được áp dụng qua `cx.theme()` và phải nhất quán trên toàn window. Nó không chứa `Document`, `OcrJob`, `CanonicalOcrResult`, Settings draft hoặc selection của màn hình.

#### Application-scoped state

State phải sống qua việc chuyển màn hình và phục vụ nhiều use case. `AppView` sở hữu lifecycle của các Entity application-scoped thông qua `ApplicationRuntime`:

```text
ApplicationRuntime
├── ApplicationEventHub
├── SettingsStore
├── ProviderRegistryStore
├── DocumentStore
├── OcrJobStore
├── OcrCoordinator
├── OcrResultStore
├── HistoryStore
├── NotificationCenter
└── ExportCoordinator
```

Các service/store này không phải một `Global<AppState>`. Mỗi Entity có trách nhiệm và API riêng; view chỉ nhận capability handle tối thiểu.

#### Screen-local state

State chỉ phục vụ ngữ cảnh của một màn hình và do Entity màn hình đó sở hữu:

```text
WorkspaceView
├── selected_document_id
├── selected_page_id
├── selected_model_id
├── preview state: zoom, pan, rotation
├── output presentation state
├── selected field/cell reference
├── editor draft, undo stack và redo stack
└── export presentation state

HistoryView
├── query
├── filter
├── sort
├── selected_history_id
├── pending delete/clear confirmation
└── history presentation state

SettingsView
├── draft: SettingsDraft
├── baseline: SettingsSnapshot
├── dirty
├── validation errors
└── save/reset presentation state
```

#### Component-local state

State ngắn hạn của component, không mang ý nghĩa domain:

```text
FocusHandle
InputState buffer
Dropdown expanded state
Hover/pressed state
Temporary dialog focus
```

Component-local state không được đưa lên application scope nếu không có use case cần nó sống lâu hơn component.

### 4.2. Sơ đồ ownership tổng thể

```text
GPUI App
│
├── Global<ThemeSettings>
│
└── Entity<AppView>
    │
    ├── ShellState
    │   ├── active_screen
    │   ├── sidebar_state
    │   └── navigation_guard
    │
    ├── ApplicationRuntime (owned struct; not a screen Entity)
    │   ├── Entity<ApplicationEventHub>
    │   ├── Entity<SettingsStore>
    │   ├── Entity<ProviderRegistryStore>
    │   ├── Entity<DocumentStore>
    │   ├── Entity<OcrJobStore>
    │   ├── Entity<OcrCoordinator>
    │   ├── Entity<OcrResultStore>
    │   ├── Entity<HistoryStore>
    │   ├── Entity<NotificationCenter>
    │   └── Entity<ExportCoordinator>
    │
    ├── Entity<WorkspaceView>
    ├── Entity<HistoryView>
    └── Entity<SettingsView>
```

`AppView` là composition root: tạo các Entity, giữ owner cấp application, inject capability vào view và điều phối navigation. `AppView` không làm proxy cho nghiệp vụ và không sở hữu chi tiết state của child view.

### 4.3. Quy tắc ownership bắt buộc

- Mỗi state có đúng một owner ghi state đó.
- Screen Entity không đọc trực tiếp state nội bộ của screen Entity khác.
- Cross-screen communication dùng domain ID, semantic command hoặc application-scoped store.
- `SettingsView` chỉ sở hữu draft; `SettingsStore` sở hữu SettingsSnapshot đã commit.
- `WorkspaceView` không đọc `SettingsView` để lấy `auto_save`, `notifications` hoặc provider configuration.
- `OcrCoordinator` sở hữu task, cancellation handle và revision check của OCR; không thuộc riêng Workspace.
- `CanonicalOcrResult` thuộc `OcrResultStore`; editor thao tác trên draft, không mutate latest result trực tiếp.
- `HistoryView` chỉ hiển thị `HistoryEntry` projection, không nhân bản toàn bộ result vào mỗi row.
- Store/coordinator không giữ strong reference ngược đến view; callback về UI dùng event hoặc `WeakEntity`.
- Entity giữ `Subscription` và `Task` phục vụ lifecycle của chính Entity đó.
- `render` chỉ đọc state và mô tả UI; command, task, persistence và event handling nằm ngoài `render`.

## 5. ApplicationRuntime và dependency injection

### 5.1. ApplicationRuntime là owner, không phải service locator

`ApplicationRuntime` nằm dưới `Entity<AppView>` để AppView giữ lifecycle. View không tìm ngược `AppView` rồi lấy service từ đó. AppView tạo dependency graph một lần ở composition root và truyền capability vào constructor của từng view.

```text
AppView owns
├── runtime.settings_store
├── runtime.provider_registry
├── runtime.document_store
├── runtime.ocr_job_store
├── runtime.ocr_coordinator
├── runtime.ocr_result_store
├── runtime.history_store
├── runtime.notification_center
└── runtime.export_coordinator

AppView injects
├── WorkspaceDependencies into WorkspaceView
├── HistoryDependencies into HistoryView
└── SettingsDependencies into SettingsView
```

Các dependency dài hạn được truyền dưới dạng `Entity<T>` hoặc `WeakEntity<T>` theo ownership thực tế. View không giữ reference Rust trực tiếp đến field của AppView. Khi dependency chỉ là quyền đọc hoặc command, ưu tiên capability wrapper hẹp hơn toàn bộ Entity.

### 5.2. Dependency của từng Entity

```text
WorkspaceView
├── DocumentReader
├── ModelCatalogReader
├── OcrCommands
├── OcrJobReader
├── OcrResultReader
├── ResultEditorCommands
├── ExportCommands
└── NavigationCommand callback

HistoryView
├── HistoryReader
├── HistoryCommands
├── DocumentReader
├── OcrCommands
├── OcrResultReader
├── ExportCommands
└── NavigationCommand callback

SettingsView
├── SettingsReader
├── SettingsCommands
├── ProviderRegistryReader/Commands
├── CredentialReferenceReader/Commands
└── ThemePreferenceCommands
```

Dependency cụ thể được ánh xạ như sau:

| Entity | Được phép đọc | Được phép ghi/phát command | Không được truy cập trực tiếp |
| --- | --- | --- | --- |
| `WorkspaceView` | `DocumentStore`, `ProviderRegistryStore`, `OcrJobStore`, `OcrResultStore`, committed settings qua coordinator | `DocumentStore` import command, `OcrCoordinator`, editor/result save, export, navigation | `SettingsView`, `HistoryView`, keyring secret, raw provider client |
| `HistoryView` | `HistoryStore`, `DocumentStore`, `OcrResultStore`, provider model catalog | history delete/clear, retry/run OCR command, export, navigation | `WorkspaceView`, `SettingsView`, `OcrCoordinator` internals |
| `SettingsView` | committed `SettingsSnapshot`, provider registry projection, credential references | save settings, provider registry update, keyring command, theme preference command | `WorkspaceView`, `HistoryView`, OCR task/result internals |
| `OcrCoordinator` | settings snapshot, provider registry, document source, credentials | `OcrJobStore`, `OcrResultStore`, `ApplicationEventHub` | mọi view |

Một view có thể giữ `WeakEntity<T>` tới store/service để tránh kéo dài lifecycle của dependency khi view bị đóng. ApplicationRuntime vẫn là strong owner. Async task dùng weak handle tới Entity UI cần cập nhật và phải bỏ qua kết quả khi Entity đã bị hủy.

### 5.3. Vì sao Workspace không đọc SettingsView?

`SettingsView` chỉ là UI editor của draft. Nó không tồn tại như một service và có thể chưa được khởi tạo hoặc không hiển thị. Luồng đúng là:

```text
WorkspaceView
    └── OcrCommands.submit(RunOcr { document_id, model_id })
            └── OcrCoordinator
                ├── đọc committed SettingsSnapshot từ SettingsStore
                ├── đọc model/provider từ ProviderRegistryStore
                ├── lấy credential qua CredentialStore/keyring boundary
                └── tạo và chạy OcrJob
```

Khi Save Settings thành công, `SettingsStore` cập nhật committed snapshot. `OcrCoordinator` đọc snapshot mới ở lần command tiếp theo; không cần callback trực tiếp từ SettingsView sang WorkspaceView.

## 6. ApplicationEventHub và event contract

### 6.1. Vai trò

`ApplicationEventHub` là boundary truyền **application/domain event** giữa các service và projection store. Nó không phải source of truth, không thay thế store và không chứa toàn bộ application state.

```text
Command từ view
        ↓
Service/coordinator xử lý nghiệp vụ
        ↓
ApplicationEventHub phát event typed
        ↓
Store/workflow cập nhật projection hoặc side effect
        ↓
View subscribe vào state owner cần render
```

View không phải consumer chính của mọi domain event. View subscribe vào `HistoryStore`, `OcrJobStore`, `OcrResultStore`, `SettingsStore` hoặc `NotificationCenter` để nhận state đã được cập nhật.

### 6.2. Ownership và lifecycle

```text
Entity<AppView>
└── ApplicationRuntime (owned field)
    ├── Entity<ApplicationEventHub>
    │   ├── OcrCoordinator publishes
    │   ├── DocumentStore publishes
    │   └── SettingsStore publishes
    ├── Entity<OcrJobStore> subscribes/updates
    ├── Entity<OcrResultStore> receives result handoff and persists
    ├── Entity<HistoryStore> subscribes/updates
    └── Entity<NotificationCenter> subscribes/updates
```

- `ApplicationEventHub` chỉ có một owner cấp application là `ApplicationRuntime`.
- Coordinator/store phát event qua capability publisher, không giữ reference mạnh đến view.
- Projection store giữ subscription tới event source cần thiết trong lifecycle của store.
- Subscription được lưu trong owner tương ứng, không tạo trong `render` và không `detach()` mặc định.
- EventHub không replay event. Nếu cần recovery sau khi app mở lại, store đọc persistence; không dựa vào event cũ trong memory.
- Consumer phải xử lý event idempotently theo `event_id`, aggregate ID và revision khi event có thể đến lại.

### 6.3. Hình dạng event

Event chỉ chứa dữ liệu định danh và metadata tối thiểu cần để consumer đọc state mới:

```text
ApplicationEvent
├── event_id
├── occurred_at
├── source
└── payload
```

Payload không chứa raw document content, API key, credential, toàn bộ OCR result hoặc dữ liệu tài chính không cần thiết. Các event chính:

```text
DocumentImported {
    document_id,
    page_count,
}

DocumentImportFailed {
    request_id,
    error_kind,
}

OcrJobQueued {
    job_id,
    document_id,
    revision,
}

OcrJobStarted {
    job_id,
    document_id,
    revision,
}

OcrJobProgressed {
    job_id,
    document_id,
    revision,
    progress,
}

OcrJobCompleted {
    job_id,
    document_id,
    revision,
    result_id,
}

OcrJobFailed {
    job_id,
    document_id,
    revision,
    error_kind,
}

OcrJobCancelled {
    job_id,
    document_id,
    revision,
}

OcrResultSaved {
    result_id,
    document_id,
    revision,
}

OcrResultSaveFailed {
    document_id,
    revision,
    error_kind,
}

SettingsCommitted {
    settings_revision,
    changed_sections,
}

ProviderRegistryChanged {
    registry_revision,
}

HistoryEntryChanged {
    history_id,
    document_id,
}

HistoryEntryDeleted {
    history_id,
    document_id,
}

ExportCompleted {
    export_id,
    result_id,
    format,
}

ExportFailed {
    export_id,
    result_id,
    format,
    error_kind,
}
```

`HistoryEntryChanged` là event projection thông báo state đã thay đổi; nó không phải command. `OcrJobCompleted` có `revision` để consumer bỏ qua result cũ. Không dùng event để truyền `CanonicalOcrResult` giữa view; consumer đọc result từ `OcrResultStore` bằng `result_id` hoặc `document_id`.

### 6.4. Ai publish và ai consume?

| Event | Publisher | Consumer chính | View nhận thay đổi qua |
| --- | --- | --- | --- |
| `DocumentImported` | `DocumentStore` | document catalog, `WorkspaceView` workflow | `DocumentStore` |
| `DocumentImportFailed` | import workflow | `NotificationCenter`, `WorkspaceView` command state | `NotificationCenter`/local state |
| `OcrJobQueued/Started/Progressed` | `OcrCoordinator` | `OcrJobStore`, `HistoryStore`, `NotificationCenter` khi cần | `OcrJobStore`/`HistoryStore` |
| `OcrJobCompleted` | `OcrCoordinator` sau khi `OcrResultStore` chấp nhận result | `OcrJobStore`, `HistoryStore`, auto-save workflow, `NotificationCenter` | job/result/history stores |
| `OcrJobFailed/Cancelled` | `OcrCoordinator` | `OcrJobStore`, `HistoryStore`, `NotificationCenter` | job/history/notification stores |
| `OcrResultSaved` | `OcrResultStore` | `HistoryStore`, export/history projection | `OcrResultStore`/`HistoryStore` |
| `OcrResultSaveFailed` | `OcrResultStore` | `NotificationCenter`, save owner | save state/notification |
| `SettingsCommitted` | `SettingsStore` | `ThemeSettings` controller, `OcrCoordinator` cache invalidation, locale/notification consumers | settings-dependent state |
| `ProviderRegistryChanged` | `ProviderRegistryStore` | Workspace model catalog, OCR validation | `ProviderRegistryStore` |
| `HistoryEntryChanged/Deleted` | `HistoryStore` | history observers | `HistoryStore` |
| `ExportCompleted/Failed` | `ExportCoordinator` | `NotificationCenter`, export owner | export/notification state |

View không tự subscribe vào `OcrCoordinator` chỉ để cập nhật History hoặc notification. Nếu Workspace cần progress của tài liệu đang chọn, Workspace subscribe vào `OcrJobStore`; nếu cần output, subscribe vào `OcrResultStore`.

### 6.5. Direct subscription và application event khác nhau

Cả hai đều dùng GPUI subscription, nhưng ở hai boundary khác nhau:

```text
Direct entity subscription:
    View → một Entity cụ thể
    Dùng cho state/presentation hẹp, ví dụ InputState → HistoryView.

Application event propagation:
    Service → ApplicationEventHub → store/workflow → view
    Dùng cho nghiệp vụ có nhiều consumer hoặc phải sống qua navigation.
```

Với OCR, `OcrCoordinator` giao canonical result cho `OcrResultStore` trước. Chỉ khi store chấp nhận result theo revision thì coordinator mới phát `OcrJobCompleted` một lần. `OcrJobStore`, `HistoryStore`, auto-save workflow và `NotificationCenter` xử lý event. Sau đó `WorkspaceView` và `HistoryView` subscribe vào state owner của chúng. Không để từng view tự lặp lại nghiệp vụ “lưu result”, “cập nhật history” hoặc “tạo notification”.

## 7. Use case và event flow

### 7.1. Import tài liệu

```text
User chọn file/drop file
    → WorkspaceView phát ImportFiles
    → DocumentStore validate path, permission, extension và kích thước
    → parse metadata/pages trên background executor
    → thành công: tạo DocumentId/PageId và lưu Document
    → DocumentStore phát DocumentImported
    → Workspace cập nhật document catalog và chọn document mới
    → thất bại: phát DocumentImportFailed
    → NotificationCenter tạo lỗi an toàn để hiển thị
```

`DocumentImported` chỉ mang `document_id` và `page_count`. Raw content không đi qua event hoặc log.

### 7.2. Chạy OCR thành công

```text
WorkspaceView
    → OcrCommands.submit(RunOcr { document_id, model_id })
    → OcrCoordinator xác thực ModelId và lấy Document reference
    → tạo OcrJobId + revision mới
    → phát OcrJobQueued
    → chạy cloud request ngoài render
    → phát OcrJobStarted/Progressed
    → nhận ProviderRawResponse
    → adapter tạo VLMExtractionResponse
    → normalizer tạo CanonicalOcrResult
    → OcrCoordinator giao result cho OcrResultStore
    → OcrResultStore kiểm tra document/revision và chấp nhận result mới
    → nếu stale, bỏ qua result và không phát completion event
    → nếu accepted, OcrCoordinator phát OcrJobCompleted
    → OcrJobStore chuyển job Completed
    → HistoryStore đọc result mới và upsert HistoryEntry projection
    → nếu auto-save bật, result persistence workflow lưu result
    → NotificationCenter tạo notification nếu notifications bật
    → Workspace đọc OcrResultStore và render output mới
```

`OcrCoordinator` không giữ strong reference tới Workspace. Workspace có thể bị đổi screen mà job vẫn tiếp tục.

### 7.3. OCR stale result, retry và cancel

```text
Retry hoặc Run lại
    → OcrCoordinator tạo revision mới
    → revision cũ không còn là current revision của document
    → worker cũ trả result
    → OcrResultStore/OcrCoordinator bỏ qua result cũ
    → không ghi đè result mới và không phát OcrResultSaved cho revision cũ
```

```text
WorkspaceView hoặc HistoryView
    → CancelOcr { job_id }
    → OcrCoordinator kiểm tra job/revision
    → cancel task nếu còn khả năng hủy
    → phát OcrJobCancelled
    → OcrJobStore và HistoryStore cập nhật projection
    → NotificationCenter chỉ thông báo nếu policy yêu cầu
```

Cancel/retry command có thể đến từ nhiều view, nhưng chỉ `OcrCoordinator` được phép thay đổi lifecycle của job.

### 7.4. Mở lại document từ History

```text
HistoryView
    → user chọn HistoryId
    → HistoryStore trả HistoryEntry
    → phát OpenDocument { document_id }
    → AppView kiểm tra navigation guard rồi chuyển Workspace
    → WorkspaceView.open_document(document_id)
    → DocumentStore đọc metadata/pages
    → OcrResultStore đọc latest successful result
    → Workspace chọn page và render preview/output
```

Chỉ truyền `DocumentId` hoặc `HistoryId`; không truyền Entity của HistoryView, toàn bộ Document hoặc toàn bộ result sang Workspace.

### 7.5. Chỉnh sửa và lưu OCR result

```text
User edit field/cell
    → Workspace ResultEditorState tạo draft change
    → cập nhật undo/redo và dirty local state
    → không mutate latest CanonicalOcrResult

User Save
    → ResultEditorState gửi SaveResultDraft
    → OcrResultStore kiểm tra base_result_id/revision
    → persistence thành công: tạo result version mới
    → phát OcrResultSaved
    → HistoryStore cập nhật latest successful result/projection
    → editor thay baseline bằng result mới và clear dirty
    → thất bại: phát OcrResultSaveFailed
    → giữ draft, hiển thị lỗi retryable, không xóa result cũ
```

### 7.6. Settings draft, save và tác động application-wide

```text
SettingsView mở
    → SettingsStore đọc committed SettingsSnapshot
    → SettingsView tạo draft + baseline

User thay đổi option
    → chỉ cập nhật draft và dirty

User Save Changes
    → SettingsStore.validate/save(draft)
    → thành công: commit snapshot và tăng settings_revision
    → phát SettingsCommitted
    → ThemeSettings áp dụng preference mới
    → OcrCoordinator đọc snapshot mới cho command tiếp theo
    → NotificationCenter/locale consumer cập nhật nếu cần

Save thất bại
    → giữ draft và baseline cũ
    → SettingsView nhận save error
    → không phát SettingsCommitted
```

Theme có thể áp dụng live preview khi người dùng chọn radio, nhưng preview đó phải phân biệt với committed preference. `Reset` trả draft về baseline hoặc default theo policy; không xóa Document, OcrResult hoặc History.

### 7.7. Provider/model thay đổi trong Settings

```text
SettingsView
    → ProviderRegistryCommands.update(draft registry)
    → ProviderRegistryStore validate và commit
    → phát ProviderRegistryChanged
    → Workspace model catalog refresh
    → selected_model_id không hợp lệ chuyển sang SelectedModelUnavailable
```

Credential/API key đi qua keyring boundary riêng. Không đưa secret vào `Provider`, `ProviderRegistryChanged`, view state, event log hoặc `ApplicationEventHub` payload.

### 7.8. Export result

```text
WorkspaceView hoặc HistoryView
    → ExportCommands.export(result_id, format)
    → ExportCoordinator đọc OcrResultStore
    → serialize/export ở background executor
    → thành công: phát ExportCompleted
    → thất bại: phát ExportFailed
    → owner view cập nhật export state
    → NotificationCenter hiển thị thông báo an toàn nếu bật
```

Exporter đọc `CanonicalOcrResult`, không đọc trực tiếp editor control hoặc view state của màn hình khác.

### 7.9. Xóa history

```text
HistoryView
    → chọn HistoryId hoặc Clear History
    → tạo confirmation nếu thao tác không undo được
    → phát DeleteHistory command với scope rõ ràng
    → HistoryStore thực hiện policy đã chốt
    → phát HistoryEntryDeleted cho từng entry thành công
    → lỗi một phần trả danh sách entry chưa xóa
    → DocumentStore/OcrResultStore chỉ xóa nếu delete policy yêu cầu
```

Xóa History projection không mặc định xóa source file hoặc canonical result.

## 8. State bất đồng bộ

Mọi resource đọc file, gọi cloud model, history hoặc persistence nên có state rõ ràng:

```text
Idle
Loading { previous: Option<T> }
Loaded(T)
Failed { previous: Option<T>, error: AppError }
Cancelled { previous: Option<T> }
```

Khi refresh, giữ dữ liệu cũ nếu phù hợp và hiển thị loading riêng. Callback async dùng weak entity, kiểm tra entity còn sống và kiểm tra revision trước khi cập nhật. Task thuộc service/coordinator nếu workflow phải sống qua navigation; task chỉ cập nhật presentation thuộc view có thể do view giữ.

## 9. Command boundary

Command là yêu cầu thay đổi hoặc bắt đầu workflow. Event là thông báo việc đã xảy ra; không dùng event để thay command.

```text
OpenScreen(AppScreen)
OpenDocument(DocumentId)
ImportFiles(Vec<FileReference>)
RunOcr { document_id, model_id }
CancelOcr(OcrJobId)
RetryOcr(OcrJobId)
RunOcrWithModel { document_id, model_id }
DeleteHistory { history_id, scope }
ClearHistory { scope }
SaveResultDraft { base_result_id, document_id, draft }
ExportResult { result_id, format }
UpdateSettings(SettingsDraft)
SaveSettings
UpdateProviderRegistry(ProviderRegistryDraft)
```

Command được phát từ view qua capability hoặc callback semantic. Service/coordinator xác thực command và là owner duy nhất của mutation tương ứng. `model_id` thuộc command/configuration boundary để chọn model chạy; không trở thành field persisted của `OcrJob` hoặc `OcrResult`.

## 10. Persistence boundary

Domain model không phụ thuộc trực tiếp vào JSON, SQLite hoặc implementation storage cụ thể. Tạo boundary repository/store sau khi model ổn định:

```text
DocumentStore
OcrJobStore
OcrResultStore
HistoryStore
SettingsStore
ProviderRegistryStore
CredentialStore (keyring boundary)
```

Credential/API key không nằm trong `ProviderRegistryStore`; Settings dùng keyring `4.2.0` để lưu secret riêng.

Mỗi store trả lỗi có kiểu rõ ràng. Migration phải được lên kế hoạch trước khi thay đổi định dạng dữ liệu đã lưu.

## 11. Thứ tự triển khai model/state

1. ID, enum trạng thái và primitive types.
2. `Document` và `DocumentPage` với page coordinate.
3. `Provider` registry, `OcrModel` và Settings/keyring boundary.
4. `OcrJob`, `OcrJobStore` và revision policy.
5. `ExtractedField`, `TableColumn`, `TableRow`, `TableCell` và `ExtractedTable`.
6. Ba response contract, normalizer và JSON Schema v1.
7. `CanonicalOcrResult`, `OcrResultStore` và `HistoryEntry` projection.
8. `ApplicationEventHub` và typed event consumers.
9. `ApplicationRuntime`/store ownership và capability handles.
10. `WorkspaceView`, `HistoryView`, `SettingsView` state owners.
11. Repository/persistence và recovery.
12. Cloud provider adapter, OCR worker, editor draft và export workflow.

## 12. Test nền tảng

- Provider registry cho phép một provider có nhiều model nhưng chỉ có một base URL.
- Credential không xuất hiện trong provider serialization, event payload hoặc log.
- `row_type` chỉ nhận `Header` hoặc `Data`.
- Table cell chấp nhận string/integer; extracted field chỉ chấp nhận string.
- Cell có span hợp lệ và một page duy nhất.
- Bounding box dùng pixel page coordinate.
- VLM response chấp nhận thiếu bounding box/confidence.
- Revision cũ không thể ghi đè result mới và không phát event saved cho result stale.
- JSON Schema từ chối field/table có thuộc tính ngoài contract chính.
- Trạng thái loading/failed/cancelled giữ dữ liệu cũ đúng quy định.
- ID selection không thay đổi khi danh sách được lọc hoặc sắp xếp.
- Mỗi event có payload tối thiểu, không chứa raw document hoặc secret.
- `OcrJobCompleted` cập nhật đúng `OcrJobStore`, `OcrResultStore`, `HistoryStore` và notification policy.
- Consumer xử lý lặp cùng `event_id`/revision mà không tạo duplicate result hoặc history entry.
- View chỉ re-render từ store state; không tự thực hiện side effect domain khi nhận event.
- Workspace không phụ thuộc trực tiếp vào SettingsView/HistoryView.
- Chuyển screen trong lúc OCR chạy không hủy task ngoài ý muốn.
- Save Settings failure không phát `SettingsCommitted` và giữ draft.
- Delete history đúng scope, không xóa source/result ngoài policy.
