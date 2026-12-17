use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Icon,
    button::{Button, ButtonVariants as _, DropdownButton, Toggle, ToggleVariants as _},
    h_flex,
    input::{Editor, EditorState, GutterStyle},
    label::Label,
    menu::PopupMenuItem,
    v_flex,
};
use gpui_kit::*;

use app_assets::{AppIcon, IconName};
use components::IconButton;

use crate::note::{NOTE_MAX_CHARS, NoteCommand};

#[derive(IntoElement)]
pub struct NoteEditorProps {
    pub bill_id: u64,
    pub count: usize,
    pub editor: Entity<EditorState>,
    pub on_command: Box<dyn Fn(NoteCommand, &mut Window, &mut App) + 'static>,
}

impl RenderOnce for NoteEditorProps {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let id = self.bill_id;
        let full = self.count >= NOTE_MAX_CHARS;
        let on_command = Rc::new(self.on_command);
        v_flex()
            .id(("ocr-note", id))
            .test_support()
            .w_full()
            .min_h_0()
            .gap_1()
            .child(toolbar(id, full, on_command))
            .child(
                div()
                    .id(("ocr-note-count", id))
                    .test_support()
                    .child(Label::new(format!("{}/{NOTE_MAX_CHARS}", self.count))),
            )
            .child(
                div()
                    .id(("ocr-note-editor", id))
                    .test_support()
                    .w_full()
                    .min_h_16()
                    .max_h_40()
                    .child(
                        Editor::new(&self.editor)
                            .h(rems(10.))
                            .aria_label("Ghi chú")
                            .gutter_style(GutterStyle::default().with_gap(rems(0.))),
                    ),
            )
    }
}

fn toolbar(
    id: u64,
    _full: bool,
    on_command: Rc<dyn Fn(NoteCommand, &mut Window, &mut App) + 'static>,
) -> impl IntoElement {
    h_flex()
        .id(("ocr-note-toolbar", id))
        .test_support()
        .gap_1()
        .flex_wrap()
        .child(cmd_toggle(
            ("ocr-note-bold", id),
            "In Đậm",
            IconName::Bold.solid(),
            NoteCommand::Bold,
            on_command.clone(),
        ))
        .child(cmd_toggle(
            ("ocr-note-italic", id),
            "In Nghiêng",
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
                                move |_, window, cx| {
                                    on_command(NoteCommand::Heading(1), window, cx)
                                }
                            }),
                    )
                    .dropdown_menu({
                        let on_command = on_command.clone();
                        move |menu, _, _| {
                            (2u8..=6).fold(menu, |menu, level| {
                                let on_command = on_command.clone();
                                menu.item(PopupMenuItem::new(format!("H{level}")).on_click(
                                    move |_, window, cx| {
                                        on_command(NoteCommand::Heading(level), window, cx)
                                    },
                                ))
                            })
                        }
                    }),
            ),
        )
        .children(
            [
                (
                    "ocr-note-ul",
                    "Danh sách",
                    IconName::ListBullet,
                    NoteCommand::BulletList,
                ),
                (
                    "ocr-note-ol",
                    "Danh sách số",
                    IconName::NumberedList,
                    NoteCommand::OrderedList,
                ),
                (
                    "ocr-note-link",
                    "Liên kết",
                    IconName::Link,
                    NoteCommand::Link,
                ),
                (
                    "ocr-note-strike",
                    "Gạch ngang",
                    IconName::Strikethrough,
                    NoteCommand::Strikethrough,
                ),
                (
                    "ocr-note-indent",
                    "Thụt list",
                    IconName::ArrowRight,
                    NoteCommand::IndentList,
                ),
                (
                    "ocr-note-clear",
                    "Xóa định dạng",
                    IconName::ArchiveBoxXMark,
                    NoteCommand::ClearFormatting,
                ),
            ]
            .into_iter()
            .map(|(key, tooltip, icon, command)| {
                let on_command = on_command.clone();
                IconButton::new((key, id))
                    .ghost()
                    .icon(Icon::new(icon.solid()))
                    .tooltip(tooltip)
                    .on_click(move |_, window, cx| on_command(command, window, cx))
            }),
        )
}

fn cmd_toggle(
    id: impl Into<ElementId>,
    tooltip: &'static str,
    icon: AppIcon,
    command: NoteCommand,
    on_command: Rc<dyn Fn(NoteCommand, &mut Window, &mut App) + 'static>,
) -> impl IntoElement {
    Toggle::new(id)
        .ghost()
        .icon(Icon::new(icon))
        .tooltip(tooltip)
        .on_click(move |_, window, cx| on_command(command, window, cx))
}
