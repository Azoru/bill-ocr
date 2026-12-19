# RTE inline marks — chuẩn hóa, toolbar, edit

Quyết định 2026-12-18. Hiện thực: `crates/components/src/rte_model.rs` (+ toolbar/caret trong `rte_view.rs`). Khối dòng (heading/list) vẫn `lines: Vec<BlockMark>` theo logical row; prefix list **không** vào rope. Xem `docs/design.md` §4.1.

## Invariant

Mỗi thuộc tính `bold` | `italic` | `strike` | `link` là một dãy interval **nửa mở `[start, end)`**, **đôi một rời**, **không kề** (`a.end == b.start` phải gộp), **tăng dần**.

Hai cờ khác nhau được chồng (`bold 0..4` và `italic 2..6`). Cùng một cờ **không** được hai mark giao hoặc kề.

Độ phức tạp mỗi lần bật/tắt/`adjust_edit`: **O(n)** theo số interval của **một** cờ. Không sort lại (`O(n log n)`). Không quét cặp (`O(n²)`). Giữ dãy đã chuẩn; một pass hai con trỏ / splice tại chỗ.

## Toolbar (nguồn sự thật khi click)

Nút on **chỉ khi đồng nhất**: mọi byte trong selection đều có cờ đó.

- Selection mix (run + khe plain) → toolbar **off**.
- Caret rỗng: on nếu **sticky** hoặc caret có affinity trong run (`offset ∈ [start, end]` — mép phải `end` vẫn “trong run” khi gõ).

Click **không** suy từ nội dung từng đoạn. Click phủ **cả selection** bằng **phủ định toolbar**:

| Toolbar trước | Click |
|---|---|
| on (đồng nhất) | **tắt** trên cả selection = subtract |
| off (kể cả mix hoặc hết plain) | **bật** trên cả selection = union; khe thành có cờ |

Caret rỗng: click chỉ đảo sticky (link: no-op). Không đục lỗ nội dung.

Cần refresh toolbar khi **đổi selection/caret**, không chỉ khi đổi text.

## Union / subtract

- **Bật** trên `R`: mọi interval cùng cờ giao hoặc kề `R` → union với `R` → một (vài) interval đã gộp. `0..4` ∪ `2..6` → `0..6`.
- **Tắt** trên `R`: subtract. `0..4` tắt `1..2` → `0..1` và `2..4`. Mix + toolbar off **không** subtract.

## Edit / affinity

Insert không xóa, caret affinity trong run (gồm `offset == end`): **kéo `end` += new_len**. Insert giữa run: tăng `end`. Insert trước `start`: shift. Sau đó một pass gộp kề.

Heading **không** phải inline range; paint `line_byte_range`. Gõ trên dòng heading: glyph mới nhận heading; **không** sticky bold. Italic/strike/link vẫn kéo theo affinity.

Heading bật: strip **bold** trên dòng (không đụng italic/strike/link). Tắt heading **không** khôi phục bold.

## Ví dụ

- Bold `0..4` rồi bật `2..6` → một run `0..6`.
- Đồng nhất `0..4`, chọn `1..2`, toolbar on, click → `0..1` và `2..4`.
- Run `0..2` và `4..6`, chọn `0..6`, toolbar off, click → một run `0..6` (khe 2..4 thành bold).
