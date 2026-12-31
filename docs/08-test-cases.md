# Test cases cho use case và state architecture

Tài liệu này là đặc tả test case trước khi triển khai domain types, application stores, `ApplicationEventHub`, OCR coordinator và persistence. Mục tiêu là khóa hành vi theo use case, ownership và event contract; không khóa implementation cụ thể.

## 1. Quy ước

### 1.1. Cấu trúc test case

Mỗi test case có:

- **ID**: định danh ổn định.
- **Tầng**: tầng test thấp nhất đủ chứng minh hành vi.
- **Precondition**: state và fixture cần có.
- **Action**: command hoặc sự kiện được thực hiện.
- **Expected**: state, event, side effect và lỗi mong đợi.

### 1.2. Các tầng test

| Tầng | Phạm vi |
| --- | --- |
| Unit | Logic thuần, enum mapping, validation, revision, idempotency, transform và export mapping. |
| Entity | State transition, command/callback, subscription, task lifecycle và async state. |
| Integration | Nhiều store/service phối hợp qua capability hoặc `ApplicationEventHub`. |
| Headless UI | Render view thật, focus, keyboard, pointer, layout, control state và screen behavior. |
| Platform | Native dialog, filesystem permission, OS appearance, clipboard và window behavior. |

Unit/integration test không gọi OCR engine thật, cloud provider thật hoặc network thật. Dùng fake adapter, fake clock, fake persistence và fixture OCR đã ẩn danh.

### 1.3. Fixture tối thiểu

```text
Document D1
├── Page P1, page_number = 1
└── Page P2, page_number = 2

Provider PR1
├── Model M1: vision + structured output
└── Model M2: vision + structured output

OcrJob J1
└── document_id = D1, revision = 1

CanonicalOcrResult R1
└── document_id = D1, job_id = J1, revision = 1

HistoryEntry H1
└── document_id = D1, latest result = R1
```

Không dùng chứng từ thật, API key thật, raw response chứa dữ liệu cá nhân hoặc dữ liệu tài chính thật trong fixture.

## 2. State scope và ownership

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| STATE-001 | Entity | Theme là state Global | Mọi view đọc cùng active `ThemeMode` từ `Global<ThemeSettings>`. |
| STATE-002 | Entity | Active screen thuộc `AppView` | Chỉ `AppView` đổi `active_screen`; NavigationView chỉ phát command. |
| STATE-003 | Unit | History query là screen-local | Đổi query không sửa `HistoryStore` projection. |
| STATE-004 | Entity | Settings draft tách khỏi committed snapshot | Đổi control chỉ sửa draft và dirty state. |
| STATE-005 | Integration | Save Settings commit snapshot | `SettingsStore` chỉ đổi committed snapshot sau save thành công. |
| STATE-006 | Entity | Workspace selection là screen-local | Đổi selected document/page không sửa domain store. |
| STATE-007 | Integration | OCR job sống qua navigation | Chuyển screen không hủy job application-scoped ngoài ý muốn. |
| STATE-008 | Unit | Editor draft tách khỏi canonical result | Edit/undo/redo không mutate latest result trực tiếp. |
| STATE-009 | Architecture | Mỗi state có một owner ghi | Không có hai owner cùng ghi một projection hoặc committed snapshot. |
| STATE-010 | Entity | Component-local state không leak | Focus/input/dropdown state không xuất hiện trong application state. |
| STATE-011 | Entity | `ApplicationRuntime` giữ lifecycle service | Store/coordinator còn sống khi screen chuyển đổi. |
| STATE-012 | Entity | View không sở hữu application service | Drop view không làm mất store hoặc job đang chạy. |
| STATE-013 | Entity | Task thuộc đúng owner | Task workflow thuộc coordinator/store; task presentation cục bộ thuộc view. |
| STATE-014 | Entity | Subscription thuộc đúng owner | Subscription được giữ trong owner và bị drop khi owner kết thúc. |
| STATE-015 | Unit | `WeakEntity` update khi target đã drop | Callback bỏ qua target đã bị hủy, không crash. |

## 3. Dependency injection và cross-screen boundary

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| DEP-001 | Entity | Inject Workspace dependencies | Workspace nhận document/model/OCR/job/result capability cần thiết. |
| DEP-002 | Architecture | Workspace không đọc `SettingsView` | Auto-save và notification được đọc từ committed settings qua coordinator/store. |
| DEP-003 | Entity | History mở document bằng ID | History phát `OpenDocument { document_id }`, không gọi trực tiếp `WorkspaceView`. |
| DEP-004 | Integration | Settings commit không sửa Workspace trực tiếp | `SettingsStore` phát `SettingsCommitted`; consumer tự cập nhật khi cần. |
| DEP-005 | Entity | View không giữ strong reference không cần thiết | View bị drop không kéo dài lifecycle service ngoài owner runtime. |
| DEP-006 | Entity | Dependency unavailable | View/service trả lỗi typed và hiển thị lỗi phục hồi được, không panic. |
| DEP-007 | Unit | Model selector dùng `ModelId` | Worker nhận ID hợp lệ, không nhận label UI. |
| DEP-008 | Security | Credential không đi qua view | API key không xuất hiện trong view state, command log hoặc event payload. |
| DEP-009 | Architecture | Capability giới hạn quyền | Reader không thể gọi mutation nếu use case chỉ cần đọc. |
| DEP-010 | Integration | Cross-screen chỉ truyền ID/command | Không truyền Entity của screen khác hoặc toàn bộ result qua navigation. |
| DEP-011 | Entity | History retry qua coordinator | History phát retry command; chỉ coordinator tạo job mới. |
| DEP-012 | Integration | Workspace dùng committed SettingsSnapshot | Job mới dùng snapshot mới nhất, không dùng draft chưa Save. |

## 4. ApplicationEventHub

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| EVT-001 | Unit | Publish typed event | Consumer nhận đúng variant và payload. |
| EVT-002 | Unit | Event có `event_id` | Mỗi event có identity ổn định, không rỗng. |
| EVT-003 | Unit | Event có aggregate identity | Consumer xác định đúng document/job/result/history aggregate. |
| EVT-004 | Unit | Event có revision | Consumer loại event/result cũ hơn current revision. |
| EVT-005 | Integration | Duplicate event | Consumer xử lý idempotent, không tạo duplicate result/history/notification. |
| EVT-006 | Security | Event không chứa raw content | Payload không có raw document hoặc raw OCR text. |
| EVT-007 | Security | Event không chứa secret | Payload và log không có credential/API key. |
| EVT-008 | Unit | Event không thay command | Event chỉ thông báo việc đã xảy ra; action mới phải đi qua command. |
| EVT-009 | Integration | EventHub không replay | Startup recovery đọc persistence, không phụ thuộc event cũ trong memory. |
| EVT-010 | Entity | Subscription lifecycle | Subscription được giữ bởi consumer owner và drop đúng lifecycle. |
| EVT-011 | Integration | Consumer failure | Lỗi một consumer không làm crash toàn bộ application; lỗi được ghi nhận typed. |
| EVT-012 | Unit | Event ordering | Job lifecycle hợp lệ: `Queued → Started → Progressed → Completed/Failed/Cancelled`. |
| EVT-013 | Unit | Event không tự chứa state đầy đủ | Consumer đọc state mới từ store bằng ID thay vì dùng payload làm source of truth. |
| EVT-014 | Integration | Consumer nhận event khi view không mở | Store vẫn cập nhật projection; view mở sau đọc state hiện tại. |
| EVT-015 | Integration | Publish sau state acceptance | `OcrJobCompleted` chỉ phát sau khi result pass revision check. |
| EVT-016 | Unit | Event không duplicate side effect | Cùng `event_id` không tạo hai notification hoặc hai history update. |
| EVT-017 | Unit | Event source được định danh | Event có source phù hợp để trace mà không lộ dữ liệu nhạy cảm. |
| EVT-018 | Entity | Event subscription không tạo trong render | Render không tạo subscription hoặc task mới mỗi frame. |

### Event contract tối thiểu

Các event cần được test theo payload tối thiểu:

```text
DocumentImported { event_id, document_id, page_count }
DocumentImportFailed { event_id, request_id, error_kind }
OcrJobQueued { event_id, job_id, document_id, revision }
OcrJobStarted { event_id, job_id, document_id, revision }
OcrJobProgressed { event_id, job_id, document_id, revision, progress }
OcrJobCompleted { event_id, job_id, document_id, revision, result_id }
OcrJobFailed { event_id, job_id, document_id, revision, error_kind }
OcrJobCancelled { event_id, job_id, document_id, revision }
OcrResultSaved { event_id, result_id, document_id, revision }
OcrResultSaveFailed { event_id, document_id, revision, error_kind }
SettingsCommitted { event_id, settings_revision, changed_sections }
ProviderRegistryChanged { event_id, registry_revision }
HistoryEntryChanged { event_id, history_id, document_id }
HistoryEntryDeleted { event_id, history_id, document_id }
ExportCompleted { event_id, export_id, result_id, format }
ExportFailed { event_id, export_id, result_id, format, error_kind }
```

## 5. App shell và navigation

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| SHELL-001 | Headless UI | Mở app mặc định | `active_screen == Workspace`. |
| SHELL-002 | Headless UI | Workspace → History | Chỉ History active; title/content đồng bộ. |
| SHELL-003 | Headless UI | History → Settings | Chỉ Settings active; title/content đồng bộ. |
| SHELL-004 | Headless UI | Settings → Workspace | Workspace tools xuất hiện lại đúng. |
| SHELL-005 | Headless UI | Collapse sidebar | Screen hiện tại không thay đổi. |
| SHELL-006 | Headless UI | Expand sidebar | Sidebar khôi phục width hợp lệ. |
| SHELL-007 | Headless UI | Resize dưới threshold | Sidebar chuyển collapsed mode. |
| SHELL-008 | Headless UI | Collapse/expand nhiều lần | Active screen và selection không mất. |
| SHELL-009 | Entity | Navigation khi Settings clean | Chuyển screen không confirmation. |
| SHELL-010 | Entity | Navigation khi Settings dirty | Navigation guard yêu cầu policy confirmation. |
| SHELL-011 | Unit | System theme + Light | Active mode là Light. |
| SHELL-012 | Unit | System theme + VibrantLight | Active mode là Light. |
| SHELL-013 | Unit | System theme + Dark | Active mode là Dark. |
| SHELL-014 | Unit | System theme + VibrantDark | Active mode là Dark. |
| SHELL-015 | Entity | Explicit Light/Dark | OS appearance không ghi đè explicit preference. |
| SHELL-016 | Entity | Appearance đổi khi System | Theme active cập nhật đúng và chỉ một lần cho mỗi thay đổi. |
| SHELL-017 | Headless UI | Keyboard navigation | Các navigation item đi qua được bằng keyboard và có focus ring. |
| SHELL-018 | Headless UI | Active state collapsed | Icon active state vẫn nhìn thấy và có tooltip phù hợp. |

## 6. Settings

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| SET-001 | Entity | Load committed settings | View tạo draft và baseline giống snapshot. |
| SET-002 | Entity | Đổi auto-save | Draft đổi, dirty=true, committed chưa đổi. |
| SET-003 | Entity | Đổi notifications | Draft đổi, chưa phát `SettingsCommitted`. |
| SET-004 | Entity | Đổi language | Draft đổi, chưa commit. |
| SET-005 | Entity | Chọn Light/Dark/System | Preference và active resolution đúng. |
| SET-006 | Integration | Save thành công | Commit snapshot, tăng revision, phát `SettingsCommitted`. |
| SET-007 | Integration | Save thất bại | Giữ draft, giữ committed cũ, không phát commit event. |
| SET-008 | Entity | Retry save | Chỉ tạo một committed snapshot sau lần thành công. |
| SET-009 | Entity | Reset về baseline | Draft khôi phục baseline và cập nhật dirty. |
| SET-010 | Entity | Reset về default | Chỉ áp dụng khi reset policy là default. |
| SET-011 | Entity | Rời màn hình khi clean | Cho phép rời không confirmation. |
| SET-012 | Entity | Rời màn hình khi dirty | Chặn hoặc hỏi theo navigation policy. |
| SET-013 | Integration | Coordinator đọc auto-save mới | OCR job sau Save dùng committed snapshot mới nhất. |
| SET-014 | Integration | Settings đổi khi OCR đang chạy | Job hiện tại giữ policy đã snapshot; job sau dùng settings mới. |
| SET-015 | Security | Credential reference | UI chỉ thấy metadata/reference; secret nằm ở keyring. |
| SET-016 | Entity | Save button state | Save disabled hoặc không tạo request khi draft không dirty. |
| SET-017 | Entity | Save đang chạy | Tránh submit trùng; hiển thị Saving. |
| SET-018 | Entity | Settings store load failure | Hiển thị lỗi và fallback policy đã định, không mất committed state cũ. |
| SET-019 | Headless UI | Radio theme keyboard | Radio group đổi được bằng keyboard và cập nhật draft. |
| SET-020 | Headless UI | Switch disabled | Disabled switch không thay đổi draft khi tương tác. |

## 7. Provider registry và model

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| PROV-001 | Unit | Một provider có nhiều model | Registry cho phép nhiều `OcrModel`. |
| PROV-002 | Unit | Một provider có một base URL | Không tạo endpoint mâu thuẫn trong cùng provider. |
| PROV-003 | Unit | Model tham chiếu provider hợp lệ | `provider_id` phải tồn tại. |
| PROV-004 | Unit | Model tham chiếu provider không tồn tại | Registry reject bằng typed error. |
| PROV-005 | Integration | Update registry thành công | Tăng registry revision và phát event. |
| PROV-006 | Integration | Update registry thất bại | Giữ registry cũ, không phát committed change. |
| PROV-007 | Entity | Model đang chọn bị xóa | Workspace chuyển `SelectedModelUnavailable`. |
| PROV-008 | Integration | Registry changed event | Workspace refresh model catalog. |
| PROV-009 | Security | Credential không nằm trong Provider | Serialization không có API key hoặc token. |
| PROV-010 | Integration | Credential lookup thất bại | OCR không gửi request; hiển thị lỗi phục hồi được. |
| PROV-011 | Unit | Capability metadata | Vision/structured-output capability được validate đúng. |
| PROV-012 | Entity | Model catalog loading/error | Selector biểu diễn loading, empty hoặc failed đúng state. |
| PROV-013 | Security | Base URL validation | Reject URL không hợp lệ hoặc scheme không được phép. |
| PROV-014 | Integration | Đổi provider registry khi job chạy | Job hiện tại dùng snapshot đã chọn; job sau đọc registry mới. |

## 8. Import tài liệu

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| DOC-001 | Unit/Integration | Import file hợp lệ | Tạo `DocumentId`, page metadata và catalog entry. |
| DOC-002 | Integration | Import nhiều file | Mỗi file có identity riêng và kết quả độc lập. |
| DOC-003 | Unit | PDF nhiều trang | Page number bắt đầu từ 1 và tăng liên tục. |
| DOC-004 | Unit | Ảnh một trang | Tạo một page với source size đúng. |
| DOC-005 | Unit | Extension không hỗ trợ | Reject trước khi OCR. |
| DOC-006 | Integration | File không tồn tại | Phát `DocumentImportFailed`. |
| DOC-007 | Platform | Không có quyền đọc | Lỗi permission rõ ràng, không crash. |
| DOC-008 | Unit | File rỗng | Reject, không tạo document nửa chừng. |
| DOC-009 | Unit | File quá lớn | Reject hoặc state phù hợp theo size policy. |
| DOC-010 | Integration | PDF password | Failed với error kind phù hợp. |
| DOC-011 | Integration | File hỏng | Không crash, không lưu metadata dở. |
| DOC-012 | Unit | Path traversal | Reject path không hợp lệ trước file operation. |
| DOC-013 | Integration | File trùng | Áp dụng duplicate policy, không tự overwrite. |
| DOC-014 | Entity | Import async thất bại | Giữ document cũ và hiển thị lỗi. |
| DOC-015 | Integration | `DocumentImported` payload | Chỉ có document ID/page count, không có raw content. |
| DOC-016 | Entity | Cancel import | Nếu hỗ trợ cancel, task bị cancel và không tạo document hoàn chỉnh. |
| DOC-017 | Integration | Import xong khi Workspace đã đổi screen | DocumentStore vẫn commit; Workspace mở sau đọc catalog mới. |
| DOC-018 | Unit | Page identity ổn định | Refresh/parse lại không dùng index làm `PageId`. |
| DOC-019 | Security | Filename hiển thị | Filename được render an toàn, không dùng làm command/HTML. |
| DOC-020 | Integration | Startup recovery file tạm | Không tự gửi file ra cloud khi khôi phục. |

## 9. Workspace preview

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| PREV-001 | Entity | Chọn document | Selection lưu `DocumentId`. |
| PREV-002 | Entity | Chọn page | Selection lưu `PageId`. |
| PREV-003 | Headless UI | Page trước/sau | Không vượt page boundary. |
| PREV-004 | Entity | Zoom in/out | Không mất document/page selection. |
| PREV-005 | Entity | Fit to page/width | Presentation state đúng. |
| PREV-006 | Entity | Pan | Không thay đổi canonical document. |
| PREV-007 | Entity | Rotate | Không mất selected page. |
| PREV-008 | Headless UI | Bounding box trên page | Chỉ hiển thị box của page hiện tại. |
| PREV-009 | Entity | Chọn field từ output | Preview highlight đúng field/page. |
| PREV-010 | Entity | Field thiếu bounding box | Hiển thị no-location, không đoán geometry. |
| PREV-011 | Headless UI | Click bounding box | Chọn đúng field/cell reference. |
| PREV-012 | Entity | Document chưa có result | Output empty state, preview vẫn hoạt động. |
| PREV-013 | Entity | Result loading | Giữ result cũ nếu refresh policy cho phép. |
| PREV-014 | Entity | Result failed | Hiển thị lỗi retryable, không làm mất preview. |
| PREV-015 | Headless UI | Splitter | Thay đổi tỷ lệ preview/output không làm mất selection. |
| PREV-016 | Headless UI | Keyboard preview controls | Zoom/page/selection thao tác được bằng keyboard theo policy. |

## 10. OCR lifecycle

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| OCR-001 | Integration | Run OCR với model hợp lệ | Tạo job revision mới. |
| OCR-002 | Unit/Integration | Model không hợp lệ | Không tạo cloud request. |
| OCR-003 | Entity | Job transition bình thường | `Queued → Running → Completed`. |
| OCR-004 | Unit | Progress update | Progress nằm trong range và không regress nếu policy monotonic. |
| OCR-005 | Integration | Provider raw response | Adapter tạo đúng `VLMExtractionResponse`. |
| OCR-006 | Integration | Normalize thành công | Tạo canonical result đúng document/job/revision. |
| OCR-007 | Integration | Provider timeout | Job `Failed`, error typed và retryable nếu phù hợp. |
| OCR-008 | Integration | Response sai schema | Failed tại adapter/validation boundary. |
| OCR-009 | Unit | Thiếu bounding box/confidence | Chấp nhận theo schema optional. |
| OCR-010 | Entity | Cancel khi queued | Job cancelled, không gửi request. |
| OCR-011 | Entity | Cancel khi running | Hủy task nếu provider hỗ trợ. |
| OCR-012 | Entity | Cancel không thể hủy | Không giả vờ cancelled; hiển thị state thực tế. |
| OCR-013 | Integration | Retry failed job | Tạo job/revision mới, job cũ không bị xóa mơ hồ. |
| OCR-014 | Integration | Chạy lại model khác | Command dùng `ModelId` mới. |
| OCR-015 | Integration | OCR chạy khi đổi screen | Job tiếp tục vì coordinator application-scoped. |
| OCR-016 | Integration | Result stale | Không ghi đè result hiện tại. |
| OCR-017 | Integration | Duplicate completion event | Không duplicate result/history/notification. |
| OCR-018 | Integration | Job failed event | History chuyển Failed và notification theo preference. |
| OCR-019 | Integration | Job cancelled event | History chuyển Cancelled. |
| OCR-020 | Integration | Result cần review | Result/history phản ánh `NeedsReview`. |
| OCR-021 | Integration | Auto-save bật | Result hoàn tất được lưu tự động. |
| OCR-022 | Integration | Auto-save tắt | Result giữ memory/draft theo policy. |
| OCR-023 | Integration | Auto-save thất bại | Giữ result, hiển thị retryable error. |
| OCR-024 | Unit | Revision cũ trả sau job mới | Result cũ bị bỏ qua trước completion event. |
| OCR-025 | Integration | Result được accept trước completed event | Store nhận result rồi mới publish `OcrJobCompleted`. |
| OCR-026 | Integration | View đóng khi job chạy | Coordinator hoàn tất job mà không callback vào view đã drop. |
| OCR-027 | Entity | Job progress chỉ ảnh hưởng document đang chọn | Workspace không hiển thị progress nhầm document. |
| OCR-028 | Integration | Credential missing | Job fail trước provider request, không retry vô hạn. |
| OCR-029 | Integration | Provider trả lỗi an toàn | Error hiển thị không chứa raw response/secret. |
| OCR-030 | Unit | Provider response thiếu fields/tables bắt buộc | VLM validation reject. |

## 11. Canonical OCR result và JSON Schema

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| SCHEMA-001 | Unit | Canonical result hợp lệ | Pass Draft 2020-12 schema. |
| SCHEMA-002 | Unit | Thiếu required top-level field | Reject. |
| SCHEMA-003 | Unit | Field value là integer | Reject vì field chỉ nhận string. |
| SCHEMA-004 | Unit | Table cell string | Accept. |
| SCHEMA-005 | Unit | Table cell integer | Accept. |
| SCHEMA-006 | Unit | Table cell float | Reject. |
| SCHEMA-007 | Unit | `row_type=Header` | Accept. |
| SCHEMA-008 | Unit | `row_type=Data` | Accept. |
| SCHEMA-009 | Unit | Row type ngoài enum | Reject. |
| SCHEMA-010 | Unit | Confidence trong 0..1 | Accept. |
| SCHEMA-011 | Unit | Confidence ngoài range | Reject. |
| SCHEMA-012 | Unit | Bounding box integer | Accept. |
| SCHEMA-013 | Unit | Bounding box float | Reject. |
| SCHEMA-014 | Unit | Bounding box/confidence thiếu | Accept. |
| SCHEMA-015 | Unit | Extra property trong canonical contract | Reject. |
| SCHEMA-016 | Unit | Provider metadata mở | Accept metadata provider hợp lệ; secret vẫn bị policy chặn. |
| SCHEMA-017 | Unit | `normalized_value` xuất hiện | Reject hoặc không serialize theo contract hiện tại. |
| SCHEMA-018 | Unit/domain validator | Span bằng 0 | Reject ở domain validator. |
| SCHEMA-019 | Unit/domain validator | Cell vượt số row/column | Reject ở domain validator. |
| SCHEMA-020 | Unit/domain validator | Cell vượt page boundary | Reject ở domain validator. |
| SCHEMA-021 | Unit | Cell có đúng một bounding box | Reject cấu trúc nhiều box nếu model không hỗ trợ. |
| SCHEMA-022 | Unit | Field page number hợp lệ | Accept page reference theo contract; domain validator kiểm tra page tồn tại. |
| SCHEMA-023 | Unit | Table có dynamic columns | Accept columns riêng theo table. |
| SCHEMA-024 | Unit | Header lặp lại | Accept nhiều row `Header` và repeated header metadata. |
| SCHEMA-025 | Unit | Merge ngang/dọc | Accept span dương trong schema; validator kiểm tra geometry. |
| SCHEMA-026 | Unit | Result không có provider/model persisted | Reject contract nếu provider/model được thêm vào canonical result. |

## 12. OCR result editor

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| EDIT-001 | Entity | Edit field | Draft value đổi, dirty=true. |
| EDIT-002 | Unit | Field value non-string | Reject. |
| EDIT-003 | Entity | Edit table cell string | Accept. |
| EDIT-004 | Entity | Edit table cell integer | Accept. |
| EDIT-005 | Unit | Edit table cell float | Reject. |
| EDIT-006 | Entity | Mark verified | Review state đổi. |
| EDIT-007 | Entity | Mark needs review | Review state đổi. |
| EDIT-008 | Entity | Restore raw value | Draft quay về raw value. |
| EDIT-009 | Unit | Empty unreadable value | Không tự đoán dữ liệu. |
| EDIT-010 | Entity | Undo một edit | Khôi phục state trước đó. |
| EDIT-011 | Entity | Redo một edit | Áp dụng lại edit. |
| EDIT-012 | Entity | Undo sau edit mới | Redo stack invalidate đúng. |
| EDIT-013 | Integration | Save draft với base đúng | Tạo result version mới. |
| EDIT-014 | Integration | Save draft với base stale | Reject conflict, giữ draft. |
| EDIT-015 | Integration | Save thất bại | Result cũ không bị xóa. |
| EDIT-016 | Unit | Validation tổng không khớp | Warning/error có field reference. |
| EDIT-017 | Unit | Confidence thấp | Chuyển `NeedsReview` theo rule. |
| EDIT-018 | Entity | Add/delete row | Row order giữ đúng. |
| EDIT-019 | Entity | Add/delete column | Chỉ cho phép khi schema/policy cho phép. |
| EDIT-020 | Unit | Merge cell | `row_span`/`column_span` hợp lệ và không vượt boundary. |
| EDIT-021 | Entity | Chọn field trên output | Selection đồng bộ preview bằng page/field reference. |
| EDIT-022 | Entity | Click bounding box | Editor chọn đúng item, không chọn theo index. |
| EDIT-023 | Integration | Save phát `OcrResultSaved` | History projection cập nhật latest result. |
| EDIT-024 | Integration | Conflict sau result mới | Không ghi đè result mới hơn. |
| EDIT-025 | Entity | Draft giữ qua navigation | Nếu Workspace entity còn sống, draft không mất khi đổi screen. |

## 13. History

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| HIST-001 | Entity | Load history thành công | Hiển thị projection entries từ `HistoryStore`. |
| HIST-002 | Entity | Load history loading | Giữ dữ liệu cũ nếu refresh policy cho phép. |
| HIST-003 | Entity | Load history failed | Hiển thị lỗi và retry. |
| HIST-004 | Headless UI | Empty history | Hiển thị empty state. |
| HIST-005 | Unit | Search case-insensitive | Kết quả đúng theo tên/metadata được phép. |
| HIST-006 | Unit | Query không khớp | Hiển thị no-result state. |
| HIST-007 | Unit | Filter All/Completed/Failed | Kết quả đúng. |
| HIST-008 | Unit | Sort latest/oldest/name/status/confidence | Thứ tự đúng và ổn định. |
| HIST-009 | Entity | Selection sau sort | Vẫn trỏ đúng `HistoryId`. |
| HIST-010 | Entity | Selection sau filter | Không trỏ nhầm row. |
| HIST-011 | Integration | Open document | Gửi `OpenDocument { document_id }`. |
| HIST-012 | Integration | View latest result | Đọc result từ `OcrResultStore`. |
| HIST-013 | Integration | Retry failed job | Gửi retry command đúng job. |
| HIST-014 | Integration | Run với model khác | Gửi model ID mới. |
| HIST-015 | Headless UI | Delete một entry | Confirmation khi thao tác không undo được. |
| HIST-016 | Integration | Delete nhiều entry | Xóa đúng tập ID. |
| HIST-017 | Integration | Clear history | Áp dụng đúng delete scope. |
| HIST-018 | Integration | Delete partial failure | Hiển thị entry chưa xóa và lỗi phục hồi. |
| HIST-019 | Integration | Delete không xóa source ngoài policy | Document source vẫn tồn tại. |
| HIST-020 | Integration | History update từ OCR complete | Projection được upsert một lần. |
| HIST-021 | Entity | OCR đang Running | Row hiển thị status/progress phù hợp. |
| HIST-022 | Entity | Selection bị xóa | Selection clear hoặc chuyển state hợp lệ. |
| HIST-023 | Headless UI | Danh sách dài | Virtualize, không render toàn bộ row trong một frame. |
| HIST-024 | Entity | History store unavailable | Hiển thị failed state, không crash. |
| HIST-025 | Integration | History mở sau job hoàn tất | Đọc projection đã có, không cần event replay. |

## 14. Export và persistence

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| EXP-001 | Integration | Export JSON | Giữ fields, tables, confidence, geometry và metadata. |
| EXP-002 | Unit | Export CSV bảng phẳng | Mapping rows/columns đúng. |
| EXP-003 | Integration | Export nhiều table | Áp dụng export policy rõ ràng. |
| EXP-004 | Integration | Export nhiều page | Không mất page metadata. |
| EXP-005 | Unit | Export Unicode | Giữ dấu tiếng Việt. |
| EXP-006 | Unit | Export integer | Không biến đổi sai giá trị. |
| EXP-007 | Unit | Field rỗng | Xử lý theo format policy. |
| EXP-008 | Integration | Không ghi được file | Phát `ExportFailed`, không báo thành công. |
| EXP-009 | Integration | Output write interrupted | Không để file dở mà không có error state. |
| EXP-010 | Entity | Export đang chạy | UI hiển thị loading/disable command đúng. |
| EXP-011 | Integration | Export success event | `ExportCompleted` đúng result/format. |
| EXP-012 | Integration | Export failure event | `ExportFailed` đúng error kind. |
| EXP-013 | Integration | Save result success | History trỏ latest successful result. |
| EXP-014 | Integration | Save result failure | Giữ result cũ và editor draft. |
| EXP-015 | Integration | Startup recovery | Không tự động gửi lại chứng từ. |
| EXP-016 | Integration | Job chạy khi app đóng | Mark cancelled/resumable theo policy. |
| EXP-017 | Integration | Cache lifecycle | Cache bị giới hạn và dọn theo policy. |
| EXP-018 | Integration | Delete scope | Chỉ xóa history/result/cache/source đúng scope. |
| EXP-019 | Unit | Atomic output write | File đích chỉ được xem là complete sau commit thành công. |
| EXP-020 | Integration | Retry persistence | Retry không tạo duplicate version ngoài policy. |
| EXP-021 | Integration | Result save event | `OcrResultSaved` chỉ phát sau persistence thành công. |
| EXP-022 | Integration | Result save stale | Save cũ bị reject, latest result không bị overwrite. |

## 15. Notification và privacy

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| PRIV-001 | Unit | OCR completed notification | Không chứa raw text hoặc số tiền. |
| PRIV-002 | Unit | OCR failed notification | Chỉ hiển thị error kind an toàn. |
| PRIV-003 | Unit | File invalid notification | Không chứa stack trace hoặc raw path nhạy cảm. |
| PRIV-004 | Unit | Needs review notification | Chỉ chứa metadata tối thiểu. |
| PRIV-005 | Entity | Notifications disabled | Không tạo notification UI. |
| PRIV-006 | Security | Credential log inspection | Không có API key/token. |
| PRIV-007 | Security | Raw response log inspection | Không log raw response chứa dữ liệu nhạy cảm. |
| PRIV-008 | Security | Filename handling | Không dùng filename trực tiếp làm command/HTML. |
| PRIV-009 | Integration | Temporary file cleanup | Xóa theo cleanup policy. |
| PRIV-010 | Security | Path traversal | Bị reject trước file operation. |
| PRIV-011 | Entity | Notification queue lifecycle | Dismiss/expiry không làm mất domain state. |
| PRIV-012 | Unit | Error message sanitization | Error hiển thị không có secret/stack trace. |
| PRIV-013 | Integration | Notification từ background task | Event không yêu cầu view nguồn còn sống. |

## 16. Async, lifecycle và cancellation

| ID | Tầng | Test case | Expected |
| --- | --- | --- | --- |
| LIFE-001 | Entity | Entity bị drop khi task chạy | Callback không crash và không mutate entity đã drop. |
| LIFE-002 | Unit | Task trả stale revision | Không mutate state mới. |
| LIFE-003 | Entity | Store unavailable | Command trả typed error. |
| LIFE-004 | Integration | View đóng khi OCR chạy | Coordinator vẫn xử lý job. |
| LIFE-005 | Integration | View mở lại sau job hoàn tất | Đọc canonical state từ store. |
| LIFE-006 | Entity | Refresh history đang loading | Giữ projection cũ nếu policy cho phép. |
| LIFE-007 | Entity | Cancel task | Task handle được release đúng. |
| LIFE-008 | Unit | Duplicate callback | State transition không lặp sai. |
| LIFE-009 | Unit | Failure sau cancel | Cancelled không bị Failed cũ ghi đè nếu revision/state đã terminal. |
| LIFE-010 | Entity | App shutdown | Không detach task không kiểm soát. |
| LIFE-011 | Integration | Navigation khi OCR progress | Không mất job hoặc result. |
| LIFE-012 | Integration | Store subscription sau view recreate | View mới đọc current state, không cần event replay. |
| LIFE-013 | Unit | Out-of-order progress | Progress cũ hơn không rollback state mới. |
| LIFE-014 | Entity | Cancel lặp | Cancel command lặp không tạo lỗi hoặc event duplicate không hợp lệ. |
| LIFE-015 | Integration | Retry sau cancel | Retry tạo revision mới, task cũ không ghi đè. |
| LIFE-016 | Entity | Weak callback sau dependency drop | Callback xử lý `None`/unavailable bằng lỗi hoặc bỏ qua theo contract. |

## 17. Test sequence cho các use case lớn

### 17.1. Import tài liệu

```text
User chọn/drop file
→ WorkspaceView phát ImportFiles
→ DocumentStore validate path, permission, extension, size
→ parse metadata/pages ngoài render
→ success: tạo DocumentId/PageId và commit document
→ DocumentStore phát DocumentImported
→ Workspace đọc catalog và chọn document mới

failure:
→ DocumentStore phát DocumentImportFailed
→ NotificationCenter tạo lỗi an toàn
→ document cũ vẫn còn
```

Assertions tối thiểu:

- Không có raw content trong event/log.
- File lỗi không tạo document dở.
- `DocumentImported` chỉ phát sau commit thành công.
- View bị đóng không làm task import callback crash.

### 17.2. Chạy OCR thành công

```text
WorkspaceView
→ OcrCommands.submit(RunOcr { document_id, model_id })
→ OcrCoordinator validate model/document/credential
→ tạo job + revision
→ OcrJobQueued
→ OcrJobStarted/Progressed
→ ProviderRawResponse
→ VLMExtractionResponse
→ CanonicalOcrResult
→ OcrResultStore revision-check
→ accepted: OcrJobCompleted
→ OcrJobStore/HistoryStore update
→ auto-save/notification theo committed settings
→ Workspace đọc OcrJobStore/OcrResultStore để render
```

Assertions tối thiểu:

- Workspace không gọi provider trực tiếp.
- `OcrJobCompleted` chỉ phát sau result acceptance.
- Stale result không phát completion hoặc save event.
- Job tiếp tục khi đổi screen.
- Notification không chứa raw OCR.

### 17.3. Retry/cancel/stale result

```text
Retry hoặc Run lại
→ coordinator tăng revision
→ job cũ trả response muộn
→ coordinator/store reject stale result
→ job mới tiếp tục
→ chỉ revision hiện tại được commit và phát event
```

Assertions tối thiểu:

- Result cũ không overwrite result mới.
- History không rollback.
- Event duplicate không tạo duplicate side effect.
- Cancel terminal state không bị callback cũ ghi đè.

### 17.4. Settings save

```text
SettingsStore đọc committed snapshot
→ SettingsView tạo draft + baseline
→ user sửa draft
→ Save
→ validate/persist
→ success: commit + SettingsCommitted
→ consumers đọc snapshot mới

failure:
→ giữ draft
→ giữ committed cũ
→ không phát SettingsCommitted
```

### 17.5. Editor save

```text
User edit
→ ResultEditorState tạo draft/undo entry
→ SaveResultDraft
→ OcrResultStore kiểm tra base_result_id/revision
→ success: result version mới + OcrResultSaved
→ HistoryStore cập nhật projection
→ editor đổi baseline và clear dirty

failure/conflict:
→ giữ draft
→ result cũ không bị xóa
→ hiển thị lỗi retryable/conflict
```

### 17.6. History mở lại tài liệu

```text
HistoryView chọn HistoryId
→ đọc HistoryEntry projection
→ OpenDocument { document_id }
→ AppView kiểm tra navigation guard
→ Workspace chọn document
→ đọc DocumentStore và OcrResultStore
→ render preview/output
```

Assertions tối thiểu:

- Chỉ truyền ID/command.
- Không truyền Entity của screen khác.
- Selection Workspace dùng `DocumentId`/`PageId` ổn định.

## 18. Product policy pending

Các test case dưới đây phải được giữ trong test plan nhưng không được hard-code expected behavior cho đến khi sản phẩm chốt policy:

| Chủ đề | Câu hỏi cần chốt |
| --- | --- |
| Reset Settings | Reset về baseline đã lưu hay default của ứng dụng? |
| Theme preview | Áp dụng ngay khi chọn hay chỉ sau Save? |
| Delete History | Xóa projection hay cả result/cache/source? |
| Delete undo | Có recycle bin/undo không? |
| Shutdown OCR | Job đang chạy khi đóng app là cancelled hay resumable? |
| Table structure | Có cho phép thêm/xóa row/column trong MVP không? |
| Export nhiều table/page | Dùng file/sheet/section policy nào? |
| Duplicate document | Reject, warning, replace hay tạo document mới? |
| Auto-save off | Giữ result trong memory hay lưu draft riêng? |
| Cancel provider | Provider không hỗ trợ cancel hiển thị state nào? |
| Settings live preview | Preview có được persist nếu user không Save không? |
| Partial delete | Có rollback transaction hay chấp nhận partial result? |

## 19. Definition of done cho test implementation

Một use case chỉ được coi là có test đầy đủ khi:

- Có happy path.
- Có invalid input hoặc failure path phù hợp.
- Có loading/empty/failed/cancelled state nếu use case có async/lifecycle.
- Có kiểm tra owner của state bị thay đổi.
- Có kiểm tra event publisher, consumer và ordering nếu use case phát event.
- Có kiểm tra stale revision nếu workflow có thể chạy đồng thời.
- Có kiểm tra idempotency nếu event/callback có thể lặp.
- Có kiểm tra privacy boundary nếu dữ liệu đi qua log/event/notification.
- Không gọi dịch vụ thật hoặc đưa dữ liệu thật vào fixture.
- Chạy được độc lập và deterministic.

## 20. Thứ tự viết executable test

1. Primitive IDs, enum, settings dirty state và revision comparison.
2. JSON Schema structural validation và domain validator cho span/page boundary.
3. `ApplicationEventHub` event identity, ordering và idempotency.
4. Store transitions: document, settings, job, result và history.
5. `OcrCoordinator` với fake provider, fake credential store và fake persistence.
6. Editor draft, undo/redo và save conflict.
7. Export mapping và atomic output behavior.
8. Entity/subscription/async test với GPUI test support.
9. Headless UI test cho navigation, settings, history và workspace interaction.
10. Platform test cho native I/O và OS-dependent behavior.

Các test sử dụng fixture phải bảo đảm fixture đã ẩn danh và không chứa credential, raw document thật hoặc dữ liệu tài chính thật.
