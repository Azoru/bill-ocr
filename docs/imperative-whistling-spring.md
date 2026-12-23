# Context

`BillView` and `BillWorkspace` currently keep most data in memory. Attachment removal and selection have edge cases, attachment UI selection depends on list indices, Carousel code is still present, and `open_bill` records recent paths before confirming bill creation. The user wants durable per-session selection, filesystem-backed attachment storage, immediate local SQLite persistence for the complete workspace, and removal of all Carousel behavior. The implementation must preserve the current repository checkout, follow the project’s test-first gate, and report every changed file.

The user selected:
- Persist the **entire workspace** in SQLite: sessions, bills, selected bill per session, notes/decorations, OCR state/result/error, and recent items.
- In development, resolve the image root from `current_dir()/data/images`; in release, resolve it relative to the executable directory as `data/images`.

# Recommended approach

1. **Write tests first and pause for review**
   - Add model/command tests for: recent items changing only after successful bill creation; invalid/nonexistent paths not creating bills; valid attachment storage returning a stable stored object key; per-session selection fallback rules; selected/non-selected removal behavior; and persistence round-trip of the complete workspace.
   - Add tests for the no-Carousel contract at the public bills surface and for attachment click selecting by stable `BillId`, not a filtered list index.
   - Keep tests failing until the user reviews and approves them, per `CLAUDE.md`.

2. **Introduce filesystem-backed attachment storage in `crates/bills`**
   - Add the `object_store` dependency and use `object_store::local::LocalFileSystem` behind a small bills-owned storage capability (for example `attachment_store.rs`), not in the view.
   - Resolve the root as `data/images` under `current_dir()` in dev and under the executable directory in release, with a clearly testable root resolver. Avoid storing absolute user paths as the attachment identity.
   - Validate path existence and supported image type before copying bytes. Store each attachment under a stable generated object key derived from a domain-safe bill/session identity or collision-safe filename strategy; retain the stored relative key in the bill model. Keep UI display names separately from storage identity.
   - Make storage failures explicit in the command result; do not add recent items or bills unless validation, storage, and bill creation all succeed.

3. **Add SQLite persistence for the complete workspace**
   - Use `rusqlite` with named load/save methods; do not hide I/O inside every model mutation.
   - Delete the app-managed copied image file from `data/images` when its attachment is removed; never delete the user’s original upload.
   - On startup, restore persisted OCR `Loading` jobs as failed/interrupted rather than pretending they remain active.
   - Add a bills-owned persistence capability (for example `storage.rs`/`sqlite.rs`) using a local SQLite dependency and a schema/migration initializer.
   - Persist sessions, bills, per-session selected bill IDs, attachment object keys/display metadata, notes and decorations, OCR source/state/result/error, and recent item paths/metadata. Use transactions for workspace mutations so bill creation/removal, selection updates, attachment storage metadata, and recent-item changes cannot partially commit.
   - Define load/save boundaries so `BillWorkspace` can load from the database at construction and persist mutations through named methods; do not perform SQLite I/O in `render`.
   - Choose the database location under the same application data root policy, while keeping the image object root at `data/images` exactly as requested.
   - Ensure persisted `BillId`/`SessionId` counters restore without collisions after restart and after deletion.

4. **Move selection ownership fully into `Session` and implement fallback rules**
   - Use `rusqlite` for persistence, with named load/save methods rather than hidden I/O inside every model mutation. Keep `BillWorkspace`/`Session` domain operations deterministic; command/view boundaries invoke persistence explicitly.
   - Keep `selected_bill_id` only on `Session`; remove any duplicate view-owned selection state.
   - Implement `ensure_selected_bill` using the current session’s persisted selection:
     - valid current selection: always preserve it;
     - `None`: choose the last bill;
     - stale ID: choose the greatest existing bill ID smaller than the stale ID; if none exists, choose the smallest existing bill ID greater than the stale ID; if no candidate exists, leave selection `None`.
   - Do not create a bill from `ensure_selected_bill`. An empty session remains empty until a validated existing attachment is opened.
   - Persist selection changes immediately through the workspace/persistence boundary.

5. **Remove Carousel completely**
   - Delete Carousel state, subscriptions, imports, helper IDs, sync logic, and commented Carousel render code from `crates/bills/src/bill_view.rs`, `crates/bills/src/history.rs`, and any other bills code/tests. This applies to both OCR and history screens.
   - Make attachment click callbacks use the attachment’s stable `BillId` directly. The “add attachment” item is the only attachment click that invokes the open-path prompt; it must not call `ensure_selected_bill`.
   - For ordinary attachment clicks, select the stable ID, call `ensure_selected_bill`, reload the note/editor state as needed, persist selection, and notify.

6. **Define removal/update behavior**
   - Remove the selected bill from the current session, clear its selection, persist the deletion, then call `ensure_selected_bill` only for this selected-removal case. A non-selected removal must not change selection or reload the view.
   - Remove the stored attachment object and SQLite metadata transactionally or leave an explicit cleanup marker/error; never leave recent items pointing to a failed bill creation.
   - Ensure UI notification/reload occurs only when the selected bill was removed or the selected fallback actually changes.

7. **Answer/verify `flush_note_to_bill` semantics while implementing**
   - Current call sites are: RTE change subscription, RTE observe callback, `pull_editor_for_test`, selection changes before switching, `apply_note_command`, and during render when `note_reload` is false. The implementation must retain note flushing outside render-side I/O and avoid stale-session writes.
   - Refactor it to resolve the current session’s selected bill, no-op when there is no valid selection, and persist note text/decorations through the SQLite boundary after mutation. Do not use it as a fallback that creates a bill.

# Critical files

- `crates/bills/src/model.rs` — Session/Bill/Workspace state, IDs, selection, removal, counters.
- `crates/bills/src/commands.rs` — validated open flow, recent-item ordering, storage/persistence integration.
- `crates/bills/src/bill_view.rs` — remove duplicate selection state, delete Carousel behavior, stable-ID attachment callbacks, selected-removal refresh, note flushing.
- `crates/bills/src/history.rs` — update mock/seeding and any bill creation to the validated/persisted APIs.
- `crates/bills/src/lib.rs` — deliberate public exports.
- `crates/bills/Cargo.toml` and workspace `Cargo.toml` — `object_store` and SQLite dependencies.
- `crates/shared/src/recent_items.rs` — only if persistence requires a minimal accessor/constructor; otherwise keep recent-item ownership in bills.
- `crates/app/src/main.rs` / app bootstrap — only if workspace/database initialization must be supplied at application startup.
- `crates/bills/src/model.rs` tests and bills UI tests — regression coverage.

# Verification

- After test review approval, run focused unit tests for model, storage, commands, and persistence round-trips.
- Run `cargo test -p bills` and any directly affected crate tests.
- Run `cargo clippy -p bills --all-targets -- -D warnings` and fix findings introduced by this change; report unrelated pre-existing failures separately.
- Verify attachment storage in dev-root mode and release/executable-root mode through injected/testable root resolution, without writing outside the repository test fixture.
- Verify the complete workspace SQLite round-trip, including Unicode note text/decorations, OCR loaded/failed states, recent items, selected IDs per session, deletion, and ID counter restoration.
- Verify no Carousel symbols or behavior remain in the bills production surface, and verify attachment clicks use stable bill IDs.
- Review the final diff against `docs/design.md` and `CLAUDE.md`, then report every changed file and each test/Clippy result.