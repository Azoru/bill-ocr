use app_assets::IconName;
use constants::app_prelude::{AppControlSizeExt, AppIconSizeExt, AppTypographyExt};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use settings::{ThemePreference, set_preference};

pub(crate) struct SettingsView {
    theme_preference: ThemePreference,
    auto_save: bool,
    notifications: bool,
    language: &'static str,
}

impl SettingsView {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            theme_preference: cx
                .try_global::<settings::ThemeSettings>()
                .map_or(ThemePreference::System, settings::ThemeSettings::preference),
            auto_save: true,
            notifications: true,
            language: "English",
        }
    }

    fn set_theme(
        &mut self,
        preference: ThemePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if set_preference(preference, window.appearance(), cx).is_ok() {
            self.theme_preference = preference;
            cx.notify();
        }
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        let theme_preference = self.theme_preference;
        let auto_save = self.auto_save;
        let notifications = self.notifications;
        let language = self.language;

        v_flex()
            .id("settings-screen")
            .size_full()
            .min_h_0()
            .bg(cx.theme().background)
            .child(
                v_flex()
                    .w_full()
                    .max_w(px(760.))
                    .gap_1()
                    .p(px(32.))
                    .child(div().app_headline_lg().child("Settings"))
                    .child(
                        div()
                            .app_body_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child("Configure how OptiScan processes and presents your documents."),
                    )
                    .child(Separator::horizontal().my(px(20.)).color(cx.theme().border))
                    .child(settings_section(
                        "Appearance",
                        "Choose the application theme.",
                        theme_options(theme_preference, view.clone()),
                        cx,
                    ))
                    .child(Separator::horizontal().my(px(20.)).color(cx.theme().border))
                    .child(settings_section(
                        "Application",
                        "General behavior and display preferences.",
                        v_flex()
                            .gap_3()
                            .child(settings_switch_row(
                                "Auto-save results",
                                "Save OCR results automatically after processing.",
                                auto_save,
                                "auto-save-switch",
                                view.clone(),
                                cx,
                            ))
                            .child(settings_switch_row(
                                "Notifications",
                                "Show a notification when processing completes.",
                                notifications,
                                "notifications-switch",
                                view.clone(),
                                cx,
                            ))
                            .child(language_row(language, view.clone(), cx)),
                        cx,
                    ))
                    .child(Separator::horizontal().my(px(20.)).color(cx.theme().border))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_end()
                            .gap_2()
                            .child(
                                Button::new("reset-settings")
                                    .outline()
                                    .app_control_sm()
                                    .child("Reset"),
                            )
                            .child(
                                Button::new("save-settings")
                                    .primary()
                                    .app_control_sm()
                                    .child("Save Changes"),
                            ),
                    ),
            )
    }
}

fn settings_section(
    title: &'static str,
    description: &'static str,
    content: impl IntoElement,
    cx: &App,
) -> impl IntoElement {
    v_flex()
        .w_full()
        .gap_3()
        .child(div().app_title_sm().child(title))
        .child(
            div()
                .app_body_sm()
                .text_color(cx.theme().muted_foreground)
                .child(description),
        )
        .child(content)
}

fn theme_options(preference: ThemePreference, view: WeakEntity<SettingsView>) -> impl IntoElement {
    let selected_index = match preference {
        ThemePreference::Light => 0,
        ThemePreference::Dark => 1,
        ThemePreference::System => 2,
    };
    RadioGroup::horizontal("theme-preference")
        .selected_index(Some(selected_index))
        .on_change(move |index, window, cx| {
            let preference = match index {
                0 => ThemePreference::Light,
                1 => ThemePreference::Dark,
                _ => ThemePreference::System,
            };
            let _ = view.update(cx, |view, cx| view.set_theme(preference, window, cx));
        })
        .children([
            Radio::new("theme-light")
                .label("Light")
                .child(Icon::new(IconName::Sun.outline()).app_icon_sm()),
            Radio::new("theme-dark")
                .label("Dark")
                .child(Icon::new(IconName::Moon.outline()).app_icon_sm()),
            Radio::new("theme-system")
                .label("System")
                .child(Icon::new(IconName::ComputerDesktop.outline()).app_icon_sm()),
        ])
}

fn settings_switch_row(
    title: &'static str,
    description: &'static str,
    checked: bool,
    id: &'static str,
    view: WeakEntity<SettingsView>,
    cx: &App,
) -> impl IntoElement {
    let next = if id == "auto-save-switch" { 0 } else { 1 };
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            v_flex()
                .gap_1()
                .child(div().app_label_lg().child(title))
                .child(
                    div()
                        .app_body_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(description),
                ),
        )
        .child(
            Switch::new(id)
                .checked(checked)
                .on_change(move |value, _, cx| {
                    let _ = view.update(cx, |view, cx| {
                        if next == 0 {
                            view.auto_save = *value;
                        } else {
                            view.notifications = *value;
                        }
                        cx.notify();
                    });
                }),
        )
}

fn language_row(
    language: &'static str,
    view: WeakEntity<SettingsView>,
    cx: &App,
) -> impl IntoElement {
    let language = language.to_string();
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            v_flex()
                .gap_1()
                .child(div().app_label_lg().child("Language"))
                .child(
                    div()
                        .app_body_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Language used for the application interface."),
                ),
        )
        .child(
            h_flex()
                .gap_1()
                .child(language_choice(
                    "English",
                    language == "English",
                    view.clone(),
                ))
                .child(language_choice(
                    "Vietnamese",
                    language == "Vietnamese",
                    view,
                )),
        )
}

fn language_choice(
    label: &'static str,
    active: bool,
    view: WeakEntity<SettingsView>,
) -> impl IntoElement {
    Button::new(format!("language-choice-{label}"))
        .when(active, |this| this.primary())
        .when(!active, |this| this.outline())
        .app_control_sm()
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |view, cx| {
                view.language = label;
                cx.notify();
            });
        })
        .child(label)
}
