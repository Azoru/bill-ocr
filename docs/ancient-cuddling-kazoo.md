# Context

`crates/ocr` hiện có API DeepInfra đồng bộ ở cấp queue/task: `run_deepinfra` và `run_deepinfra_document` xử lý từng ảnh riêng lẻ. Người dùng muốn bổ sung một cơ chế queue bất đồng bộ để xử lý nhiều request cùng lúc, nhưng không vượt quota request/phút và không chờ toàn bộ batch hiện tại mới dispatch task tiếp theo.

Các quyết định đã xác nhận:
- Số request chạy đồng thời: configurable worker slots.
- Rate limit: global theo từng queue.
- Quota: sliding window 60 giây.
- Queue overflow: không giới hạn.
- Public API: `OcrQueue::submit`.
- Vòng đời: per batch; queue phục vụ một batch rồi kết thúc khi các task hoàn tất.
- Retry: mỗi HTTP attempt, kể cả retry, tính một request vào quota.
- Cancellation: hủy đầy đủ cả task đang chờ và request HTTP đang chạy.
- Quota request/phút: bắt buộc cấu hình, không có default.
- Cancel public API: handle có `cancel()` và future kết quả.

# Recommended approach

1. **Khóa contract bằng test trước trong `crates/ocr`**
   - Thêm test cho `QueueConfig` từ chối quota bằng 0, worker slots bằng 0 và nhận cấu hình hợp lệ.
   - Thêm test `OcrQueue::submit` trả handle ngay, nhiều task được submit mà không chờ task trước hoàn tất.
   - Thêm test worker slot configurable: số task đang chạy không vượt `max_concurrent_requests`.
   - Thêm test sliding-window limiter: mỗi HTTP attempt chỉ bắt đầu khi quota còn slot; task sau được dispatch ngay khi có slot worker và quota, không đợi toàn bộ queue.
   - Thêm test retry: mỗi attempt chiếm quota riêng.
   - Thêm test handle cancel cho task đang chờ và task đang chạy; kết quả trả lỗi hủy rõ ràng.
   - Dùng mock transport/injectable request runner thay vì gọi DeepInfra thật trong unit tests.
   - Dừng sau khi test đỏ để review trước khi triển khai production code.

2. **Thiết kế API queue trong `crates/ocr/src/queue.rs`**
   - Thêm `QueueConfig { max_concurrent_requests, requests_per_minute }`, cả hai bắt buộc hợp lệ.
   - Thêm `OcrQueue::new(config)` và `OcrQueue::submit(...)`.
   - `submit` tạo một task độc lập và trả `OcrTaskHandle`; handle cung cấp future kết quả typed `OcrDocument`/task error và `cancel()`.
   - Queue dùng worker slots bằng semaphore; mỗi worker nhận task kế tiếp ngay sau khi hoàn tất task hiện tại, không dùng barrier chờ toàn batch.
   - Queue theo batch giữ shared dispatcher/rate limiter cho các task đã submit; khi queue bị drop, các task chưa hoàn tất bị hủy theo lifecycle per-batch.

3. **Rate limiter sliding window global theo queue**
   - Dùng mutex-protected deque các `Instant` của những HTTP attempt đã bắt đầu.
   - Trước mỗi attempt, loại timestamp cũ hơn 60 giây; nếu còn quota thì ghi timestamp và chạy request ngay.
   - Nếu đầy quota, chỉ task đó sleep/await đến khi timestamp cũ nhất hết cửa sổ rồi thử lại; task khác không bị chặn nếu quota/worker slot phù hợp.
   - Mỗi retry gọi limiter lại, nên mỗi attempt tính quota.
   - Không dùng fixed window và không dùng một delay chung cho toàn batch.

4. **Cancellation đầy đủ**
   - Handle sở hữu cancellation primitive dùng chung với task executor.
   - `cancel()` đánh dấu canceled và abort task Tokio tương ứng để request HTTP đang chạy bị abort; task chờ không được bắt đầu request.
   - Các điểm await (worker slot, rate-limit sleep, HTTP request, response parse) phải kiểm tra cancellation và trả `OcrQueueError::Cancelled` ổn định.
   - Không để task bị cancel giữ worker slot hoặc timestamp quota lâu hơn cần thiết.

5. **Tích hợp với backend DeepInfra hiện tại**
   - Tách request execution hiện tại trong `crates/ocr/src/deepinfra.rs` thành hàm có thể được queue gọi cho từng attempt, không đổi prompt/schema/model mặc định.
   - Giữ `run_deepinfra_document` cho single request; queue tái sử dụng cùng `DeepInfraConfig`, `parse_document`, retry và `OcrDocument`.
   - Không đưa API key vào log/error công khai.
   - Không ghi streaming chunk ra stdout; queue chỉ trả kết quả qua handle.
   - Re-export `OcrQueue`, `QueueConfig`, `OcrTaskHandle` và queue error từ `crates/ocr/src/lib.rs`.

6. **Verification**
   - Chạy `cargo test -p ocr` và test queue với mock clock/transport deterministic.
   - Chạy `cargo clippy -p ocr --all-targets -- -D warnings`.
   - Chạy `cargo check -p bills -p bill-ocr` để bảo đảm crate downstream không bị phá vỡ.
   - Chạy test DeepInfra contract hiện tại trong `ocr-cli` để bảo đảm backend cũ không bị thay đổi ngoài ý muốn.
   - Không chạy network test thật trong unit suite; nếu có credential/fixture thì chỉ chạy smoke test riêng, báo rõ kết quả.
