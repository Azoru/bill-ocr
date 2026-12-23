# CLAUDE.md

Project rules for **bill-ocr**: a GPUI Kit desktop app for Windows and macOS, currently Windows-first. Follow [GPUI Kit Coding Guides](https://gpui-kit.com/docs/coding-guides/) and this file. Prefer the nearest crate’s existing code over other UI frameworks.

## Implementation and review workflow

The session directly implements requested changes in the current repository checkout. Do not delegate implementation to subagents or other sessions, and do not split work into separate implementation lanes.

- Before implementing any feature or bug fix, write the relevant tests first and stop for the user to review them. Do not write or modify production implementation code until the user explicitly approves proceeding after reviewing the tests.
- After the user approves implementation, make the smallest necessary production changes in the current checkout and review the diff against `docs/design.md` and this file.
- Always report what changed, including the files changed and the purpose of each change.
- Never mark a task `done` if unit tests did not pass (`cargo test` on touched crates) or if Clippy still reports errors on those crates.
- After implementing any module/crate, always run `cargo clippy -p <crate> --all-targets -- -D warnings` (or the equivalent for every touched crate). Fix every Clippy finding. Implementation is not complete until Clippy exits 0 with `-D warnings`.
- After `done`, leave the task row marked `done` so progress is visible. Do not reopen without a new design change.

## User-mandated workflow rules

- **Never use a worktree** unless the user explicitly requests it. If a worktree appears necessary, stop and ask the user for permission before creating or entering one.
- **Always write tests first and wait for user review before implementing.** For every feature or bug fix, create the relevant test(s) and stop for the user to review them. Do not write or modify production implementation code until the user explicitly approves proceeding after reviewing the tests.

## Project layout

Cargo workspace. Binary lives in `crates/app`; features are crates. Do not revive a top-level `src/`.

```text
crates/
├── app/         # Window bootstrap only. Compose features. No domain logic.
├── bills/       # Bill workspace: model, commands, views. Public boundary: lib.rs
├── components/  # Reusable UI (IconButton, RTE). No bill/OCR domain.
├── ocr/         # OCR jobs and results. No UI unless a view is added here.
└── shared/      # Only stable contracts used by more than one crate (e.g. recent_items)
```

Dependencies: `app` → `bills` → `ocr` / `shared` / `components`. Keep the graph acyclic. Features may depend on `gpui-kit`. `shared` must not depend on features or on GPUI unless a contract truly needs it. `components` must not depend on `bills`, `ocr`, or `app`.

**New UI components:** always ask the user whether the type lives in `crates/components` or outside it (feature crate / new crate). Do not choose the location silently.

- Organize by **capability**, not by role folders (`models/`, `views/`, `modals/` across the repo).
- Keep a capability as modules until a crate boundary has a concrete benefit (lifecycle, ownership, independent API).
- Do not turn `shared` into a dump. If only one crate owns it, put it in that crate.
- Keep model fields and internal modules private. Re-export a small public surface from `lib.rs`.
- Cross-crate: pass a deliberate type (Entity/handle, domain ID, command, event). Do not clone whole collections across boundaries.

Windows build flags live in `.cargo/config.toml` under `[target.x86_64-pc-windows-msvc]` (`+crt-static`). Do not put `[build]` / target rustflags on a workspace `Cargo.toml` package that no longer exists.

- Windows-first is not Windows-only. Ordinary `cargo build`, `cargo run`, and `cargo test` must use the host target; never commit a global `build.target` override or platform-wide flags/linkers.
- Keep platform flags and linkers in target-specific tables; scope platform-specific dependencies and code with target conditions / `cfg` when needed.
- Use explicit `--target` only for intentional cross-compilation with the required target toolchain, linker, and SDK available.
- Verify native commands on the available host and report unavailable platform checks honestly; one host passing does not guarantee all platforms work.

## Bootstrap and GPUI

- Initialize GPUI Kit **once** (`init(cx)`) before creating component-backed views.
- `Root` belongs at the **first level of every window**, not once per page. It owns overlays, notifications, focus restore, tooltips, menus, text selection.
- `Entity` is retained state. `render` returns a fresh frame description. Do not keep `Context`, `App`, or `Window` past the call that provided them. Keep Entities, `WeakEntity`, focus/scroll handles, or domain IDs.
- `Context<Self>`: this entity’s mutations, listeners, events, `notify`. `App`: globals and entity lookup. `Window`: focus, actions, dispatch, keyed state, measurement, animation.

Current bootstrap (`crates/app/src/main.rs`): `application().with_assets(...).run` → `init` → `open_window` → `BillView`. When adding Root, wrap the window content once at that open site.

## Required Guides for current component work

The coordinator and all agents must read and follow the relevant official Guides when changing these existing uses, and review and test the work against them. If a Guide conflicts with the project rules or design, or is unavailable, report the concrete conflict or unavailable source and do not invent guidance. The [component catalog](https://gpui-kit.com/component/) is separate component documentation, not a replacement for the Guides.

- [RenderOnce](https://gpui-kit.com/docs/render-once/) — value-like component composition, including the note toolbar.
- [Entity](https://gpui-kit.com/docs/entity/) and [Event](https://gpui-kit.com/docs/event/) — retained Editor, input and carousel state and their subscriptions in the bill and history views.
- [Focus](https://gpui-kit.com/docs/focus/) — keyboard focus for the history input and note editor, and Root's focus handling.
- [Icons & Assets](https://gpui-kit.com/docs/assets/) — `Icon` / `IconName` in the bill and note views and asset registration in the app.
- [Testing](https://gpui-kit.com/docs/test/) — component interaction and native snapshots; apply the project-specific testing rules below.

## Component unit

- Default to `RenderOnce` for value-like UI: props and callbacks from the caller’s current state. Small keyed state is fine; it is not a View lifecycle.
- Use `Entity<T>` + `Render` for retained behavior: subscriptions, async, history, child entities, incremental updates. **Create those entities in the owner (constructor / named method), never inside `render`.**
- Not every visual fragment is an Entity.

## State and text

- Narrowest owner: domain in the feature model/view; transient UI in the rendering view; reusable behavior in component state; tiny local in GPUI keyed state; app-wide services as globals.
- Controlled values: owner holds the value, callbacks request change, owner updates and `cx.notify()`. One source of truth.
- `cx.notify()` after mutations that affect render. `cx.emit` for semantic events. `subscribe`/`observe` for entity lifetime. Store subscription handles on the owner. Dropping unsubscribes. Do not detach recurring view subscriptions by default.
- Child → parent: `WeakEntity` only. Failed upgrade is normal.
- Do not notify on reads, derived values, or from `render`. Batch related fields, notify once.
- Prevent feedback loops when syncing external values with user input (origin flag or snapshot compare).

**Text:** `SharedString` for UI text retained across frames or closures (labels, titles, placeholders). Clone the handle, not heap bytes. `String` for editing/assembly; `&str` for temporary reads. At API boundaries, keep transport data; put display text in the view/domain model.

## Identity

`ElementId` keys local/component state. Use **stable domain IDs**. Namespace child IDs by owner. Never use translated labels, list indices, or `Uuid::new_v4()` in `render`. Changing an ID resets identity (transitions, overlays, scroll, persistence too).

## Render and UI

- `render` is declarative: read, derive, compose. Domain work, parsing, I/O, and heavy mutation live in named methods or services.
- Application render callbacks are **side-effect-free** (measurement/redraw may run them often).
- Prefer GPUI Kit semantic components (`Button`, menus, Select, …). Do not rebuild them from `div`. `Button` for commands (including quiet ones). `Link` only for external URLs/email.
- Fluent GPUI Component traits. `.when` / `.when_some` for small refinements; Rust `if`/`match` for substantially different trees.
- Theme tokens and rem-scale helpers (`p_2`, `gap_3`, `text_sm`). No raw product colors, radii, or `px(...)` in app UI unless there is a documented physical, measured, raster, or theme-definition reason. Convenience and screenshot matching are not reasons.
- Base font size is app zoom. Invalidate layout caches when rem size changes.
- `h_flex` centers on the cross axis; `v_flex` stretches. Full-height columns in a row need `items_stretch()`, `h_full()`, or explicit alignment.
- One owner per scroll region. Shrinking flex children need `min_w_0()` / `min_h_0()`. Put `Scrollable` on the panel; padding inside it. No accidental nested scroll.

## Events, focus, async

- Pointer callbacks for pointer-only behavior. GPUI **Actions** for anything that also needs keys, menus, or multiple entry points. One command, many surfaces.
- Bind keys **before** `cx.set_menus`. Rebuild menus after keymap changes.
- Explicit `FocusHandle` on the keyboard owner. Don’t focus every render. Modals trap focus and restore the previous target.
- Tasks start from events, lifecycle, or named methods — **never unconditionally from `render`**. Weak entities for work that must not keep a closed view alive. Recurring tasks stored on the owner (drop cancels). Detach one-shots only if they must outlive the view.
- Explicit async states: idle / loading / loaded / failed. Reject stale results with a revision or identity. Mutate entities on the app context; heavy work on background executors.

## Lists

Virtualize anything that can grow past a small bound. Separate source data, filter/sort, selection, viewport, and row render. Don’t clone the whole dataset each frame.

## API and names

- Views named after product concepts (`BillView`, not `MainWidget`). Handlers named after intent.
- Modules: singular product names (`bill_view`, `recent_items`). Types/Actions: `UpperCamelCase`. Functions/fields: `snake_case`.
- Precise domain words (`bill`, `ocr_job`, `ocr_result`). Avoid `data`, `process`, `manager` unless that is the meaning.
- New public structs with public fields: `#[non_exhaustive]` plus constructor/`Default`/builders.
- Selected ≠ focused ≠ hovered ≠ confirmed. `readonly` is one word.

## Testing and review

Follow [GPUI Kit Test](https://gpui-kit.com/docs/test/). There is **no** `VisualTestContext` in that guide; do not invent it.

### Layers

1. Ordinary `#[test]` — pure transforms, validation, in-memory state (`ocr`, `bills` models).
2. `#[gpui_kit::test]` + `TestAppContext` — entities, actions, subscriptions, tasks; open a window when the behavior needs one.
3. UI integration — production view + constructor, real GPUI interactions, then **native snapshot + application result**.
4. Offscreen pixels — `HeadlessAppContext` / `render_to_image` where the platform renderer exists. **Windows: Kit’s pinned platform has no offscreen renderer; skip pixel tests, do not fake images.** Native/OS behavior stays on platform tests.

### App crate setup

- `gpui-kit` `test-support` only in **dev-dependencies**, same version as the normal dependency.
- Keep the feature off ordinary builds.
- **Do not** `use gpui_kit::*;` in files that define tests — the Kit `test` macro can shadow Rust `#[test]`. Import types explicitly.
- Overlays, menus, tooltips need `Root` (this app: `gpui_kit::open_window`).

### UI test sequence

1. `cx.update(gpui_kit::init)` once.
2. Open the **production** window/view (`open_app_window` / same constructor as the app).
3. `window.render_frame(cx)` before the first query and after direct state, focus, or resize.
4. Query **observed** IDs. Custom `div`s: `.id(...).test_support()` **before** `.track_focus` if both apply.
5. Interact (`click`, `press`, `input`, scoped `within`). Re-query; snapshots do not update in place.
6. Assert native properties **and** app state together.

### Queries and snapshots

- `TestWindowExt`: `find` / `try_find` / `find_all` / `within`. Window-wide `find` panics if missing or ambiguous. Use `within` instead of extra test-only wrappers.
- `TestQueryExt`: `find_by_label` (exact, case-sensitive a11y name), `find_all_by_role`.
- `ElementSnapshot` (immutable, last completed paint): `role`, `path`, `bounds`, `visible`, `focused`, `disabled`, `label`, `description`, `placeholder`, `value`, `checked`, `indeterminate`, `selected`, `expanded`. Optional bool/string: **`None` means unavailable, not false.** Do not treat `disabled() != Some(true)` as “enabled”.
- Label is a11y name, not painted text. Value is a11y value, not pixels or selected item ID. Do not add a11y props only to make an assertion pass.
- `find_all` order is y then x, not business order. Do not query unobserved text or offscreen virtual rows.

### Interaction and async

- Prefer `TestWindowExt` (`click`, `press`, `input`). `input` does not focus or replace the whole value; it is not full OS IME (`TestInput` is handler protocol only).
- After leaving `update_window`, `cx.run_until_parked()` drains queued work; it does **not** finish timers. Use `TestAppContextExt::wait_for(handle, timeout, condition)` **outside** `update_window` for deferred work. Do not `poll` a `Task` with `Waker::noop` as the wait strategy.
- `simulate_window_resize` / `simulate_window_scale_factor_change` then `render_frame` before layout asserts.
- Disabled: attempt the interaction and assert app state unchanged — not optional snapshot readers.

### Unicode (UTF-8 / UTF-16)

ASCII-only tests are not enough wherever text is sliced, indexed, capped, compared by length, mapped to Editor/LSP offsets, or shown in Vietnamese UI.

- **UTF-8:** `&str` indexes are **bytes**. Multi-byte scalars (Vietnamese `ễ`, `ế`, …; 2–4 byte) must appear in tests. Never `s[..i]` / `s[i..]` without a char boundary. `end - 1` is not the previous character.
- **UTF-16:** LSP `Position.character` and some Editor APIs count UTF-16 units, not UTF-8 bytes. BMP Vietnamese is 1 unit but 2–3 UTF-8 bytes; supplementary (emoji) is 2 UTF-16 units. Tests must cover both when converting to/from rope/byte offsets.
- **Length:** `len()` is bytes; user-facing caps (`char_cap`, `n/1000`) use Unicode scalars (`chars().count()`), not bytes and not UTF-16 units unless the API says so.
- If a function takes an offset into a `&str`, add at least one test with a 3-byte Vietnamese character at/just after that offset (caret, selection end, insert, delete, row/line lookup, inlay).

### Do not (tests)

- Grep source (`contains("Dock")`) as a substitute for UI tests.
- Constant-only tests as the only proof of layout (pane `px` constants without a painted tree).
- Screenshot assertions on Windows.
- `#[should_panic]` when an interaction + app result can prove the rule.
- ASCII-only coverage for offset/slice/length/cap code that can see real note or OCR text.

### Review gate

Add a failing regression test before a reproducible bugfix. Before changing code: nearest crate, `lib.rs`, current GPUI Kit signatures — not React/Dioxus.

A UI task is not `done` until the matching layer’s tests pass (`cargo test -p <crate>`) **and** Clippy is clean (`cargo clippy -p <crate> --all-targets -- -D warnings`). Compilation is not UI quality. Also check: ownership, `RenderOnce` vs Entity, stable IDs, theme/rem, keyboard/focus, loading/empty/error, crate graph.

## Do not

- One Entity holding unrelated app state.
- Business logic or networking inside long `render` methods.
- Hard-coded colors/radii; custom clickable `div`s instead of `Button`.
- Duplicate controlled state; notify loops.
- Feature crates depending on `app`.
- Copying sample crate names (`workspace`, `search`, `settings`) that are not this product.
