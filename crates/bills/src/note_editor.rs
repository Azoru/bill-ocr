use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Icon,
    button::{Button, ButtonVariants as _, DropdownButton, Toggle, ToggleVariants as _},
    h_flex,
    label::Label,
    menu::PopupMenuItem,
    scroll::ScrollableElement as _,
    text::TextView,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use unicode_segmentation::UnicodeSegmentation as _;

use app_assets::{AppIcon, IconName};

fn note_grapheme_move(note: &str, cursor: usize, right: bool) -> usize {
    if right {
        note.grapheme_indices(true)
            .map(|(index, _)| index)
            .find(|&index| index > cursor)
            .unwrap_or(note.len())
    } else {
        note.grapheme_indices(true)
            .map(|(index, _)| index)
            .take_while(|&index| index < cursor)
            .last()
            .unwrap_or(0)
    }
}

use crate::note::{NOTE_MAX_CHARS, NoteCommand, note_char_len};

actions!(
    note_editor,
    [
        NoteLeft,
        NoteRight,
        NoteSelectLeft,
        NoteSelectRight,
        NoteSelectAll,
        NoteEnter,
        NoteBackspace,
        NoteDelete,
        NoteUp,
        NoteDown,
        NoteSelectUp,
        NoteSelectDown,
        NoteHome,
        NoteEnd,
        NoteSelectHome,
        NoteSelectEnd,
        NoteCopy,
        NoteCut,
        NotePaste
    ]
);

pub(crate) fn bind_note_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", NoteUp, Some("BillNote")),
        KeyBinding::new("down", NoteDown, Some("BillNote")),
        KeyBinding::new("shift-up", NoteSelectUp, Some("BillNote")),
        KeyBinding::new("shift-down", NoteSelectDown, Some("BillNote")),
        KeyBinding::new("home", NoteHome, Some("BillNote")),
        KeyBinding::new("end", NoteEnd, Some("BillNote")),
        KeyBinding::new("shift-home", NoteSelectHome, Some("BillNote")),
        KeyBinding::new("shift-end", NoteSelectEnd, Some("BillNote")),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-c"
            } else {
                "ctrl-c"
            },
            NoteCopy,
            Some("BillNote"),
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-x"
            } else {
                "ctrl-x"
            },
            NoteCut,
            Some("BillNote"),
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-v"
            } else {
                "ctrl-v"
            },
            NotePaste,
            Some("BillNote"),
        ),
        KeyBinding::new("left", NoteLeft, Some("BillNote")),
        KeyBinding::new("right", NoteRight, Some("BillNote")),
        KeyBinding::new("shift-left", NoteSelectLeft, Some("BillNote")),
        KeyBinding::new("shift-right", NoteSelectRight, Some("BillNote")),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            NoteSelectAll,
            Some("BillNote"),
        ),
        KeyBinding::new("enter", NoteEnter, Some("BillNote")),
        KeyBinding::new("backspace", NoteBackspace, Some("BillNote")),
        KeyBinding::new("delete", NoteDelete, Some("BillNote")),
    ]);
}

#[derive(IntoElement)]
pub struct NoteEditorProps {
    pub bill_id: u64,
    pub markdown: SharedString,
    pub on_command: Box<dyn Fn(NoteCommand, &mut App) + 'static>,
    pub input: Entity<crate::bill_view::BillView>,
}

impl RenderOnce for NoteEditorProps {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.bill_id;
        let count = note_char_len(&self.markdown);
        let full = count >= NOTE_MAX_CHARS;
        let markdown = self.markdown.clone();
        let on_command = std::rc::Rc::new(self.on_command);
        let input = self.input;
        let focus = input.read(cx).note_focus.clone();
        let layout = input.read(cx).note_layout.clone();
        let scroll = input.read(cx).note_scroll.clone();

        v_flex()
            .id(("ocr-note", id))
            .test_support()
            .w_full()
            .min_h_0()
            .gap_1()
            .child(toolbar(id, full, on_command.clone()))
            .child(
                div()
                    .id(("ocr-note-count", id))
                    .test_support()
                    .child(Label::new(format!("{count}/{NOTE_MAX_CHARS}"))),
            )
            .child(
                div()
                    .id(("ocr-note-scroll", id))
                    .test_support()
                    .w_full()
                    .min_h_16()
                    .max_h_40()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .vertical_scrollbar(&scroll)
                    .child(
                        div()
                            .id(("ocr-note-buffer", id))
                            .test_support()
                            .w_full()
                            .min_h_16()
                            .key_context("BillNote")
                            .track_focus(&focus)
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteUp, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(-1, false, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteDown, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(1, false, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteSelectUp, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(-1, true, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteSelectDown, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(1, true, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteHome, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(-2, false, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteEnd, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(2, false, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteSelectHome, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(-2, true, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteSelectEnd, window, cx| {
                                    input.update(cx, |v, cx| {
                                        v.note_visual_move(2, true, window, cx)
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteCopy, _, cx| {
                                    input.update(cx, |v, cx| v.note_copy(cx));
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteCut, window, cx| {
                                    input.update(cx, |v, cx| {
                                        if v.note_copy(cx) {
                                            v.note_marked = None;
                                            v.replace_note_input(None, "", window, cx);
                                        }
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NotePaste, window, cx| {
                                    input.update(cx, |v, cx| {
                                        if let Some(text) =
                                            cx.read_from_clipboard().and_then(|item| item.text())
                                        {
                                            v.note_marked = None;
                                            v.replace_note_input(None, &text, window, cx);
                                        }
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteLeft, window, cx| {
                                    input.update(cx, |view, cx| view.note_move(false, window, cx));
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteRight, window, cx| {
                                    input.update(cx, |view, cx| view.note_move(true, window, cx));
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteSelectLeft, window, cx| {
                                    input
                                        .update(cx, |view, cx| view.note_select(false, window, cx));
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteSelectRight, window, cx| {
                                    input.update(cx, |view, cx| view.note_select(true, window, cx));
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteSelectAll, window, cx| {
                                    input.update(cx, |view, cx| {
                                        view.note_marked = None;
                                        view.note_row = None;
                                        view.note_preferred_x = None;
                                        view.note_selection = 0..view.note_value().len();
                                        view.note_selection_reversed = false;
                                        view.note_reveal = true;
                                        window.notify_text_selection_changed(&view.note_focus);
                                        cx.notify();
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteEnter, window, cx| {
                                    input.update(cx, |view, cx| {
                                        view.note_marked = None;
                                        view.replace_note_input(None, "\n", window, cx);
                                    });
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteBackspace, window, cx| {
                                    input
                                        .update(cx, |view, cx| view.note_delete(false, window, cx));
                                }
                            })
                            .on_action({
                                let input = input.clone();
                                move |_: &NoteDelete, window, cx| {
                                    input.update(cx, |view, cx| view.note_delete(true, window, cx));
                                }
                            })
                            .on_mouse_down(MouseButton::Left, {
                                let input = input.clone();
                                move |event, window, cx| {
                                    window.focus(&focus, cx);
                                    input.update(cx, |view, cx| {
                                        view.note_start_drag(event.position, window, cx);
                                    });
                                }
                            })
                            .child(NoteText::new(markdown.clone(), input, layout)),
                    ),
            )
            .child(TextView::markdown(
                ("ocr-note-preview", id),
                markdown.clone(),
            ))
    }
}

// A wrapped boundary belongs to two visual rows. Keep the active row separately
// from the byte offset so caret painting and keyboard movement agree.
#[derive(Clone, Debug)]
pub(crate) struct NoteRow {
    start: usize,
    end: usize,
    origin: Point<Pixels>,
    width: Pixels,
    newline: bool,
}

pub(crate) fn note_rows(layout: &TextLayout, note: &str) -> Vec<NoteRow> {
    let mut rows = Vec::new();
    let mut offset = 0;
    let mut y = layout.bounds().top();
    let height = layout.line_height();
    for line in layout.line_layouts() {
        let mut start = 0;
        let mut start_x = px(0.);
        for end in line
            .wrap_boundaries()
            .iter()
            .map(|b| line.runs()[b.run_ix].glyphs[b.glyph_ix].index)
            .chain(std::iter::once(line.len()))
        {
            let end_x = line.unwrapped_layout.x_for_index(end);
            rows.push(NoteRow {
                start: offset + start,
                end: (offset + end).min(note.len()),
                origin: point(layout.bounds().left(), y),
                width: end_x - start_x,
                newline: false,
            });
            start = end;
            start_x = end_x;
            y += height;
        }
        offset += line.len();
        if note.as_bytes().get(offset) == Some(&b'\n') {
            if let Some(row) = rows.last_mut() {
                row.newline = true;
            }
            offset += 1;
        }
    }
    rows
}

fn note_row_index(rows: &[NoteRow], index: usize, affinity: Option<usize>) -> Option<usize> {
    if let Some(row) = affinity.filter(|&row| {
        rows.get(row)
            .is_some_and(|r| r.start <= index && index <= r.end)
    }) {
        return Some(row);
    }
    rows.iter()
        .position(|row| row.start <= index && index <= row.end)
}

pub(crate) fn note_position(
    layout: &TextLayout,
    rows: &[NoteRow],
    index: usize,
    affinity: Option<usize>,
) -> Option<Point<Pixels>> {
    let row = &rows[note_row_index(rows, index, affinity)?];
    if index == row.start {
        return Some(row.origin);
    }
    if index == row.end {
        return Some(point(row.origin.x + row.width, row.origin.y));
    }
    layout.position_for_index(index)
}

fn note_nearest_index(
    layout: &TextLayout,
    rows: &[NoteRow],
    row: usize,
    note: &str,
    x: Pixels,
) -> usize {
    let r = &rows[row];
    note.grapheme_indices(true)
        .map(|(i, _)| i)
        .chain(std::iter::once(note.len()))
        .filter(|&i| r.start <= i && i <= r.end)
        .filter_map(|i| note_position(layout, rows, i, Some(row)).map(|p| (i, (p.x - x).abs())))
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
        .unwrap_or(r.start)
}

fn note_index_for_point(
    layout: &TextLayout,
    note: &str,
    position: Point<Pixels>,
) -> Option<(usize, usize)> {
    let rows = note_rows(layout, note);
    let first = rows.first()?;
    let row = rows
        .iter()
        .rposition(|row| position.y >= row.origin.y)
        .unwrap_or(0);
    let index = if position.y >= rows[row].origin.y + layout.line_height() {
        rows[row].end
    } else if position.y < first.origin.y {
        first.start
    } else {
        note_nearest_index(layout, &rows, row, note, position.x)
    };
    Some((index, row))
}

pub(crate) fn note_selection_bounds(
    layout: &TextLayout,
    rows: &[NoteRow],
    selection: std::ops::Range<usize>,
) -> Vec<Bounds<Pixels>> {
    let mut result = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let start = selection.start.max(row.start);
        let end = selection.end.min(row.end);
        let newline = row.newline && selection.start <= row.end && selection.end > row.end;
        if start < end || newline {
            let left = note_position(layout, rows, start, Some(i)).unwrap().x;
            let right = note_position(layout, rows, end.max(start), Some(i))
                .unwrap()
                .x;
            // The newline has no glyph; a caret-width marker makes its selection visible.
            let width = (right - left).abs() + if newline { px(1.) } else { px(0.) };
            result.push(Bounds::new(
                point(left.min(right), row.origin.y),
                size(width, layout.line_height()),
            ));
        }
    }
    result
}

struct NoteText {
    text: StyledText,
    input: Entity<crate::bill_view::BillView>,
    layout: std::rc::Rc<std::cell::RefCell<Option<TextLayout>>>,
}

impl NoteText {
    fn new(
        markdown: SharedString,
        input: Entity<crate::bill_view::BillView>,
        layout: std::rc::Rc<std::cell::RefCell<Option<TextLayout>>>,
    ) -> Self {
        let text = StyledText::new(if markdown.is_empty() {
            " ".into()
        } else {
            markdown
        });
        Self {
            text,
            input,
            layout,
        }
    }
}

impl Element for NoteText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.text.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text.prepaint(id, inspector, bounds, state, window, cx);
        *self.layout.borrow_mut() = Some(self.text.layout().clone());
        if self.input.read(cx).note_reveal {
            let input = self.input.downgrade();
            window.defer(cx, move |window, cx| {
                if let Some(input) = input.upgrade() {
                    input.update(cx, |view, cx| {
                        if !std::mem::take(&mut view.note_reveal) {
                            return;
                        }
                        let layout = view.note_layout.borrow();
                        let Some(layout) = layout.as_ref() else {
                            return;
                        };
                        let cursor = if view.note_selection_reversed {
                            view.note_selection.start
                        } else {
                            view.note_selection.end
                        };
                        let rows = note_rows(layout, view.note_value());
                        let Some(caret) = note_position(
                            layout,
                            &rows,
                            cursor.min(view.note_value().len()),
                            view.note_row,
                        ) else {
                            return;
                        };
                        let viewport = view.note_scroll.bounds();
                        let delta = if caret.y < viewport.top() {
                            viewport.top() - caret.y
                        } else if caret.y + layout.line_height() > viewport.bottom() {
                            viewport.bottom() - caret.y - layout.line_height()
                        } else {
                            return;
                        };
                        let mut offset = view.note_scroll.offset();
                        offset.y += delta;
                        view.note_scroll.set_offset(offset);
                        cx.notify();
                        window.refresh();
                    });
                }
            });
        }
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = self.text.layout().clone();
        let view = self.input.read(cx);
        let selection = view.note_selection.clone();
        let focus = view.note_focus.clone();
        let reversed = view.note_selection_reversed;
        let affinity = view.note_row;
        let note = view.note_value().to_owned();
        let line_height = layout.line_height();
        let rows = note_rows(&layout, &note);
        for bounds in note_selection_bounds(&layout, &rows, selection.clone()) {
            window.paint_quad(fill(bounds, cx.theme().selection));
        }
        self.text
            .paint(id, inspector, bounds, state, prepaint, window, cx);
        if focus.is_focused(window) {
            let cursor = if reversed {
                selection.start
            } else {
                selection.end
            };
            if let Some(position) = note_position(&layout, &rows, cursor.min(note.len()), affinity)
            {
                // A one-device-independent-pixel caret is a physical text insertion indicator.
                window.paint_quad(fill(
                    Bounds::new(position, size(px(1.), line_height)),
                    cx.theme().foreground,
                ));
            }
        }
        let input = self.input.downgrade();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble {
                return;
            }
            if let Some(input) = input.upgrade() {
                input.update(cx, |view, cx| {
                    if view.note_dragging {
                        if event.pressed_button == Some(MouseButton::Left) {
                            view.note_drag_position = Some(event.position);
                            let viewport = view.note_scroll.bounds();
                            let edge = point(
                                event.position.x,
                                event
                                    .position
                                    .y
                                    .max(viewport.top())
                                    .min(viewport.bottom() - px(1.)),
                            );
                            view.note_pointer(edge, true, window, cx);
                        } else {
                            view.note_stop_drag();
                        }
                    }
                });
            }
        });
        let input = self.input.downgrade();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            if let Some(input) = input.upgrade() {
                input.update(cx, |view, cx| {
                    if view.note_dragging {
                        let viewport = view.note_scroll.bounds();
                        let edge = point(
                            event.position.x,
                            event
                                .position
                                .y
                                .max(viewport.top())
                                .min(viewport.bottom() - px(1.)),
                        );
                        view.note_pointer(edge, true, window, cx);
                        view.note_stop_drag();
                    }
                });
            }
        });
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
    }
}

fn toolbar(
    id: u64,
    full: bool,
    on_command: std::rc::Rc<dyn Fn(NoteCommand, &mut App) + 'static>,
) -> impl IntoElement {
    h_flex()
        .id(("ocr-note-toolbar", id))
        .test_support()
        .gap_1()
        .flex_wrap()
        .child(cmd_toggle(
            ("ocr-note-bold", id),
            "",
            "In Đậm",
            IconName::Bold.solid(),
            NoteCommand::Bold,
            on_command.clone(),
        ))
        .child(cmd_toggle(
            ("ocr-note-italic", id),
            "",
            "Nghiêng",
            IconName::Italic.solid(),
            NoteCommand::Italic,
            on_command.clone(),
        ))
        .child(
            div().id(("ocr-note-heading", id)).test_support().child(
                DropdownButton::new(("ocr-note-heading-dd", id))
                    .button(
                        Button::new(("ocr-note-heading-h1", id))
                            .ghost()
                            .label("H1")
                            .tooltip("Tiêu đề")
                            .on_click({
                                let on_command = on_command.clone();
                                move |_, _, cx| on_command(NoteCommand::Heading(1), cx)
                            }),
                    )
                    .dropdown_menu({
                        let on_command = on_command.clone();
                        move |menu, _, _| {
                            (2u8..=6).fold(menu, |menu, level| {
                                let on_command = on_command.clone();
                                menu.item(PopupMenuItem::new(format!("H{level}")).on_click(
                                    move |_, _, cx| on_command(NoteCommand::Heading(level), cx),
                                ))
                            })
                        }
                    }),
            ),
        )
        .child(cmd_button(
            ("ocr-note-quote", id),
            "Trích dẫn",
            NoteCommand::Quote,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-ul", id),
            "Danh sách",
            NoteCommand::BulletList,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-ol", id),
            "Danh sách số",
            NoteCommand::OrderedList,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-link", id),
            "Liên kết",
            NoteCommand::Link,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-strike", id),
            "Gạch ngang",
            NoteCommand::Strikethrough,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-todo", id),
            "Việc cần làm",
            NoteCommand::Todo,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-indent", id),
            "Thụt list",
            NoteCommand::IndentList,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-rule", id),
            "Đường kẻ",
            NoteCommand::HorizontalRule,
            on_command.clone(),
        ))
        .child(cmd_button(
            ("ocr-note-clear", id),
            "Xóa định dạng",
            NoteCommand::ClearFormatting,
            on_command.clone(),
        ))
        .when(full, |el| el)
}

fn cmd_toggle(
    id: impl Into<ElementId>,
    label: &'static str,
    tooltip: &'static str,
    icon: AppIcon,
    command: NoteCommand,
    on_command: std::rc::Rc<dyn Fn(NoteCommand, &mut App) + 'static>,
) -> impl IntoElement {
    Toggle::new(id)
        .ghost()
        .label(label)
        .icon(Icon::new(icon))
        .tooltip(tooltip)
        .on_click(move |_, _, cx| on_command(command, cx))
}

fn cmd_button(
    id: impl Into<ElementId>,
    label: &'static str,
    command: NoteCommand,
    on_command: std::rc::Rc<dyn Fn(NoteCommand, &mut App) + 'static>,
) -> impl IntoElement {
    Button::new(id)
        .ghost()
        .label(label)
        .tooltip(label)
        .on_click(move |_, _, cx| on_command(command, cx))
}

impl crate::bill_view::BillView {
    fn note_stop_drag(&mut self) {
        self.note_dragging = false;
        self.note_drag_position = None;
        self.note_drag_task = None;
    }

    fn note_start_drag(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.note_stop_drag();
        self.note_dragging = true;
        self.note_drag_position = Some(position);
        self.note_pointer(position, false, window, cx);
        self.note_drag_task = Some(cx.spawn_in(window, async move |view, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(30))
                    .await;
                let result = view.update_in(cx, |view, window, cx| {
                    if !view.note_dragging {
                        return false;
                    }
                    if !view.note_focus.is_focused(window) {
                        view.note_dragging = false;
                        view.note_drag_position = None;
                        return false;
                    }
                    let Some(position) = view.note_drag_position else {
                        return false;
                    };
                    let viewport = view.note_scroll.bounds();
                    let delta = if position.y < viewport.top() {
                        px(12.)
                    } else if position.y > viewport.bottom() {
                        px(-12.)
                    } else {
                        return true;
                    };
                    let mut offset = view.note_scroll.offset();
                    offset.y = (offset.y + delta)
                        .max(-view.note_scroll.max_offset().y)
                        .min(px(0.));
                    view.note_scroll.set_offset(offset);
                    let edge = point(
                        position.x,
                        position
                            .y
                            .max(viewport.top())
                            .min(viewport.bottom() - px(1.)),
                    );
                    view.note_pointer(edge, true, window, cx);
                    cx.notify();
                    window.refresh();
                    true
                });
                if !matches!(result, Ok(true)) {
                    break;
                }
            }
        }));
    }

    fn note_copy(&self, cx: &mut Context<Self>) -> bool {
        if self.note_selection.is_empty() {
            return false;
        }
        if let Some(text) = self.note_value().get(self.note_selection.clone()) {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
            true
        } else {
            false
        }
    }

    fn note_visual_move(
        &mut self,
        direction: i8,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.note_marked = None;
        let cursor = if self.note_selection_reversed {
            self.note_selection.start
        } else {
            self.note_selection.end
        };
        let (index, row_index, preferred) = {
            let layout = self.note_layout.borrow();
            let Some(layout) = layout.as_ref() else {
                return;
            };
            let rows = note_rows(layout, self.note_value());
            let Some(row_index) = note_row_index(&rows, cursor, self.note_row) else {
                return;
            };
            let Some(position) = note_position(layout, &rows, cursor, Some(row_index)) else {
                return;
            };
            let preferred = self.note_preferred_x.unwrap_or(position.x);
            let target_row = match direction {
                -1 => row_index.saturating_sub(1),
                1 => (row_index + 1).min(rows.len() - 1),
                _ => row_index,
            };
            let row = &rows[target_row];
            let index = match direction {
                -2 => row.start,
                2 => row.end,
                _ => note_nearest_index(layout, &rows, target_row, self.note_value(), preferred),
            };
            (index, target_row, preferred)
        };
        self.note_row = Some(row_index);
        self.note_preferred_x = if direction.abs() == 1 {
            Some(preferred)
        } else {
            None
        };
        let note = self.note_value();
        let mut index = index.min(note.len());
        while !note.is_char_boundary(index) {
            index -= 1;
        }
        let anchor = if extend {
            if self.note_selection_reversed {
                self.note_selection.end
            } else {
                self.note_selection.start
            }
        } else {
            index
        };
        self.note_selection = anchor.min(index)..anchor.max(index);
        self.note_selection_reversed = index < anchor;
        self.note_reveal = true;
        window.notify_text_selection_changed(&self.note_focus);
        cx.notify();
    }

    fn note_pointer(
        &mut self,
        position: Point<Pixels>,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.note_marked = None;
        let (index, row) = self
            .note_layout
            .borrow()
            .as_ref()
            .and_then(|layout| note_index_for_point(layout, self.note_value(), position))
            .map(|(index, row)| (Some(index), Some(row)))
            .unwrap_or((None, None));
        self.note_row = row;
        self.note_preferred_x = None;
        if let Some(index) = index {
            let note = self.note_value();
            let mut index = index.min(note.len());
            while !note.is_char_boundary(index) {
                index -= 1;
            }
            let anchor = if extend {
                if self.note_selection_reversed {
                    self.note_selection.end
                } else {
                    self.note_selection.start
                }
            } else {
                index
            };
            self.note_selection = anchor.min(index)..anchor.max(index);
            self.note_selection_reversed = index < anchor;
            window.notify_text_selection_changed(&self.note_focus);
            cx.notify();
        }
    }

    fn note_select(&mut self, right: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.note_marked = None;
        self.note_preferred_x = None;
        let anchor = if self.note_selection_reversed {
            self.note_selection.end
        } else {
            self.note_selection.start
        };
        let cursor = if self.note_selection_reversed {
            self.note_selection.start
        } else {
            self.note_selection.end
        };
        let note = self.note_value();
        let cursor = cursor.min(note.len());
        let next = note_grapheme_move(note, cursor, right);
        self.note_row = self.note_horizontal_row(next, right);
        self.note_selection = anchor.min(next)..anchor.max(next);
        self.note_selection_reversed = next < anchor;
        self.note_reveal = true;
        window.notify_text_selection_changed(&self.note_focus);
        cx.notify();
    }

    fn note_horizontal_row(&self, index: usize, right: bool) -> Option<usize> {
        let layout = self.note_layout.borrow();
        let rows = note_rows(layout.as_ref()?, self.note_value());
        if right {
            rows.iter().position(|r| r.start <= index && index <= r.end)
        } else {
            rows.iter()
                .rposition(|r| r.start <= index && index <= r.end)
        }
    }

    fn note_move(&mut self, right: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.note_marked = None;
        self.note_preferred_x = None;
        let note = self.note_value();
        let start = self.note_selection.start.min(note.len());
        let end = self.note_selection.end.min(note.len());
        let cursor = if start != end {
            if right { end } else { start }
        } else {
            note_grapheme_move(note, start, right)
        };
        self.note_row = self.note_horizontal_row(cursor, right);
        self.note_selection = cursor..cursor;
        self.note_selection_reversed = false;
        self.note_reveal = true;
        window.notify_text_selection_changed(&self.note_focus);
        cx.notify();
    }

    fn note_delete(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.note_marked = None;
        if self.note_selection.is_empty() {
            let cursor = self.note_selection.start.min(self.note_value().len());
            let note = self.note_value();
            let other = note_grapheme_move(note, cursor, forward);
            self.note_selection = cursor.min(other)..cursor.max(other);
        }
        self.replace_note_input(None, "", window, cx);
    }

    fn note_value(&self) -> &str {
        self.selected_bill().map(|bill| bill.note()).unwrap_or("")
    }

    fn note_utf8(&self, offset: usize) -> usize {
        let mut units = 0;
        for (index, ch) in self.note_value().char_indices() {
            if units + ch.len_utf16() > offset {
                return index;
            }
            units += ch.len_utf16();
        }
        self.note_value().len()
    }

    fn note_utf16(&self, offset: usize) -> usize {
        let note = self.note_value();
        let mut offset = offset.min(note.len());
        while !note.is_char_boundary(offset) {
            offset -= 1;
        }
        note[..offset].encode_utf16().count()
    }

    fn replace_note_input(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.note_row = None;
        self.note_preferred_x = None;
        let range = range
            .map(|r| self.note_utf8(r.start)..self.note_utf8(r.end))
            .or_else(|| self.note_marked.clone())
            .unwrap_or_else(|| self.note_selection.clone());
        let note = self.note_value();
        let mut start = range.start.min(note.len());
        while !note.is_char_boundary(start) {
            start -= 1;
        }
        let mut end = range.end.min(note.len()).max(start);
        while !note.is_char_boundary(end) {
            end -= 1;
        }
        let available =
            NOTE_MAX_CHARS.saturating_sub(note.chars().count() - note[start..end].chars().count());
        let inserted: String = text.chars().take(available).collect();
        let new_note = format!("{}{}{}", &note[..start], inserted, &note[end..]);
        let cursor = start + inserted.len();
        self.set_note_text(new_note, cx);
        self.note_selection = cursor..cursor;
        self.note_selection_reversed = false;
        self.note_marked = None;
        self.note_reveal = true;
        window.notify_text_input_changed(&self.note_focus);
    }
}

impl EntityInputHandler for crate::bill_view::BillView {
    fn text_for_range(
        &mut self,
        range: std::ops::Range<usize>,
        adjusted: &mut Option<std::ops::Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.note_utf8(range.start)..self.note_utf8(range.end);
        *adjusted = Some(self.note_utf16(range.start)..self.note_utf16(range.end));
        self.note_value().get(range).map(str::to_owned)
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.note_utf16(self.note_selection.start)
                ..self.note_utf16(self.note_selection.end),
            reversed: self.note_selection_reversed,
        })
    }
    fn marked_text_range(
        &self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<std::ops::Range<usize>> {
        self.note_marked
            .as_ref()
            .map(|r| self.note_utf16(r.start)..self.note_utf16(r.end))
    }
    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.note_marked = None;
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_note_input(range, text, window, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        selected_range: Option<std::ops::Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = range
            .as_ref()
            .map(|r| self.note_utf8(r.start))
            .or_else(|| self.note_marked.as_ref().map(|r| r.start))
            .unwrap_or(self.note_selection.start);
        self.replace_note_input(range, text, window, cx);
        let end = self.note_selection.end;
        self.note_marked = (start < end).then_some(start..end);
        if let Some(selection) = selected_range {
            let start_utf16 = self.note_utf16(start);
            let length_utf16 = self.note_utf16(end) - start_utf16;
            let selection_start = self.note_utf8(start_utf16 + selection.start.min(length_utf16));
            let selection_end = self.note_utf8(start_utf16 + selection.end.min(length_utf16));
            self.note_selection = selection_start..selection_end;
            self.note_selection_reversed = false;
        }
        window.notify_text_input_changed(&self.note_focus);
        cx.notify();
    }
    fn bounds_for_range(
        &mut self,
        range: std::ops::Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let index = self.note_utf8(range.start);
        let layout = self.note_layout.borrow();
        let layout = layout.as_ref()?;
        let rows = note_rows(layout, self.note_value());
        let row = note_row_index(&rows, index, self.note_row)?;
        let start = note_position(layout, &rows, index, Some(row))?;
        let end_index = self.note_utf8(range.end).min(rows[row].end).max(index);
        let end = note_position(layout, &rows, end_index, Some(row))?;
        Some(Bounds::new(
            point(start.x.min(end.x), start.y),
            size((end.x - start.x).abs(), layout.line_height()),
        ))
    }
    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let layout = self.note_layout.borrow();
        let (index, _) = note_index_for_point(layout.as_ref()?, self.note_value(), point)?;
        Some(self.note_utf16(index))
    }
}
