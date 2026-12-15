use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Icon, IconName,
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

use crate::note::{NOTE_MAX_CHARS, NoteCommand, note_char_len};

#[derive(IntoElement)]
pub struct NoteEditorProps {
    pub bill_id: u64,
    pub markdown: SharedString,
    pub on_command: Box<dyn Fn(NoteCommand, &mut App) + 'static>,
    pub on_insert: Box<dyn Fn(&str, &mut App) + 'static>,
}

impl RenderOnce for NoteEditorProps {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let id = self.bill_id;
        let count = note_char_len(&self.markdown);
        let full = count >= NOTE_MAX_CHARS;
        let markdown = self.markdown.clone();
        let on_command = std::rc::Rc::new(self.on_command);
        let on_insert = std::rc::Rc::new(self.on_insert);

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
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .id(("ocr-note-buffer", id))
                            .test_support()
                            .w_full()
                            .on_click({
                                let on_insert = on_insert.clone();
                                move |_, _, cx| {
                                    if !full {
                                        on_insert(" ", cx);
                                    }
                                }
                            })
                            .child(Label::new(if markdown.is_empty() {
                                SharedString::from("Ghi chú")
                            } else {
                                markdown.clone()
                            })),
                    ),
            )
            .child(TextView::markdown(("ocr-note-preview", id), markdown.clone()))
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
            "Đậm",
            IconName::Plus,
            NoteCommand::Bold,
            on_command.clone(),
        ))
        .child(cmd_toggle(
            ("ocr-note-italic", id),
            "Nghiêng",
            IconName::Plus,
            NoteCommand::Italic,
            on_command.clone(),
        ))
        .child(
            div()
                .id(("ocr-note-heading", id))
                .test_support()
                .child(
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
                                        move |_, _, cx| {
                                            on_command(NoteCommand::Heading(level), cx)
                                        },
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
    icon: IconName,
    command: NoteCommand,
    on_command: std::rc::Rc<dyn Fn(NoteCommand, &mut App) + 'static>,
) -> impl IntoElement {
    Toggle::new(id)
        .ghost()
        .label(label)
        .icon(Icon::new(icon))
        .tooltip(label)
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
