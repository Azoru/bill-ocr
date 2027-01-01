use app_assets::IconName;
use constants::app_prelude::{AppControlSizeExt, AppIconSizeExt, AppRadiusExt, AppTypographyExt};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::separator::Separator;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Disableable, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use settings::{
    JsonFormatting, Language, OutputTab, ProviderSettings, RecognitionModel, SettingsDraft,
    SettingsSnapshot, SettingsStore, ThemePreference, set_preference,
};

pub(crate) struct SettingsView {
    settings_store: Entity<SettingsStore>,
    baseline: SettingsSnapshot,
    draft: SettingsDraft,
    validation_error: Option<String>,
}

impl SettingsView {
    pub(crate) fn new(settings_store: Entity<SettingsStore>, cx: &mut Context<Self>) -> Self {
        let baseline = settings_store.read(cx).snapshot().clone();
        let draft = SettingsDraft::from(&baseline);
        Self {
            settings_store,
            baseline,
            draft,
            validation_error: None,
        }
    }

    fn set_theme(
        &mut self,
        preference: ThemePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if set_preference(preference, window.appearance(), cx).is_ok() {
            self.draft.theme_preference = preference;
            cx.notify();
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        match self
            .settings_store
            .update(cx, |store, _| store.save(self.draft.clone()))
        {
            Ok(snapshot) => {
                self.baseline = snapshot;
                self.draft = SettingsDraft::from(&self.baseline);
                self.validation_error = None;
            }
            Err(error) => {
                self.validation_error = Some(error.to_string());
            }
        }
        cx.notify();
    }

    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.draft = SettingsDraft::from(&self.baseline);
        let _ = set_preference(self.draft.theme_preference, window.appearance(), cx);
        self.validation_error = None;
        cx.notify();
    }

    fn set_toggle(&mut self, toggle: SettingsToggle, value: bool, cx: &mut Context<Self>) {
        match toggle {
            SettingsToggle::AutoRunOcr => self.draft.auto_run_ocr = value,
            SettingsToggle::BoundingBoxes => self.draft.show_bounding_box_overlays = value,
            SettingsToggle::ThirdPartyProviders => self.draft.third_party_providers_enabled = value,
            SettingsToggle::AutoDeskew => self.draft.auto_deskew = value,
            SettingsToggle::IncludeBoundingBoxes => {
                self.draft.include_bounding_box_coordinates = value
            }
        }
        cx.notify();
    }

    fn set_language(&mut self, language: Language, cx: &mut Context<Self>) {
        self.draft.language = language;
        cx.notify();
    }

    fn set_output_tab(&mut self, output_tab: OutputTab, cx: &mut Context<Self>) {
        self.draft.default_output_tab = output_tab;
        cx.notify();
    }

    fn set_json_formatting(&mut self, formatting: JsonFormatting, cx: &mut Context<Self>) {
        self.draft.json_formatting = formatting;
        cx.notify();
    }

    fn change_scan_resolution(&mut self, increase: bool, cx: &mut Context<Self>) {
        let current = self.draft.minimum_scan_resolution_dpi;
        self.draft.minimum_scan_resolution_dpi = if increase {
            current.saturating_add(25)
        } else {
            current.saturating_sub(25).max(25)
        };
        cx.notify();
    }

    fn change_confidence_threshold(&mut self, increase: bool, cx: &mut Context<Self>) {
        let current = self.draft.confidence_warning_threshold_basis_points;
        self.draft.confidence_warning_threshold_basis_points = if increase {
            current.saturating_add(500).min(10_000)
        } else {
            current.saturating_sub(500)
        };
        cx.notify();
    }
}

#[derive(Debug, Clone, Copy)]
enum SettingsToggle {
    AutoRunOcr,
    BoundingBoxes,
    ThirdPartyProviders,
    AutoDeskew,
    IncludeBoundingBoxes,
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.weak_entity();
        let reset_view = view.clone();
        let save_view = view.clone();
        let theme_preference = self.draft.theme_preference;
        let language = self.draft.language;
        let recognition_model = self.draft.recognition_model;
        let auto_run_ocr = self.draft.auto_run_ocr;
        let show_bounding_boxes = self.draft.show_bounding_box_overlays;
        let third_party_providers = self.draft.third_party_providers_enabled;
        let providers = self.draft.providers.clone();
        let minimum_dpi = self.draft.minimum_scan_resolution_dpi;
        let confidence_threshold = self.draft.confidence_warning_threshold_basis_points;
        let auto_deskew = self.draft.auto_deskew;
        let output_tab = self.draft.default_output_tab;
        let json_formatting = self.draft.json_formatting;
        let include_bounding_boxes = self.draft.include_bounding_box_coordinates;
        let validation_error = self.validation_error.clone();
        let dirty = self.draft != SettingsDraft::from(&self.baseline);

        v_flex()
            .id("settings-screen")
            .size_full()
            .min_h_0()
            .bg(cx.theme().background)
            .child(
                v_flex()
                    .w_full()
                    .h_full()
                    .min_h_0()
                    .items_center()
                    .overflow_y_scrollbar()
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(px(768.))
                            .gap_6()
                            .px(px(24.))
                            .py(px(24.))
                            .child(
                                h_flex()
                                    .w_full()
                                    .items_end()
                                    .justify_between()
                                    .gap_4()
                                    .pb(px(16.))
                                    .border_b_1()
                                    .border_color(cx.theme().border)
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(div().app_headline_lg().child("Settings"))
                                            .child(
                                                div()
                                                    .app_body_sm()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("Configure OCR recognition, preprocessing, output, and appearance defaults."),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                Button::new("reset-settings")
                                                    .outline()
                                                    .app_control_sm()
                                                    .on_click(move |_, _, cx| {
                                                        let _ = reset_view.update_in(cx, |view, window, cx| {
                                                            view.reset(window, cx);
                                                        });
                                                    })
                                                    .child("Reset"),
                                            )
                                            .child(
                                                Button::new("save-settings")
                                                    .primary()
                                                    .disabled(!dirty)
                                                    .app_control_sm()
                                                    .on_click(move |_, _, cx| {
                                                        let _ = save_view.update(cx, |view, cx| view.save(cx));
                                                    })
                                                    .child("Save Changes"),
                                            ),
                                    ),
                            )
                            .child(settings_card(
                                "OCR Engine & Recognition",
                                v_flex()
                                    .w_full()
                                    .gap_4()
                                    .child(settings_value_row(
                                        "Recognition model",
                                        "Default model used for invoice and receipt extraction.",
                                        model_label(recognition_model),
                                        cx,
                                    ))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(language_row(language, view.clone(), cx))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(settings_switch_row(
                                        "Run OCR automatically",
                                        "Start recognition when a document is added to the workspace.",
                                        auto_run_ocr,
                                        "auto-run-ocr-switch",
                                        SettingsToggle::AutoRunOcr,
                                        view.clone(),
                                        cx,
                                    ))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(settings_switch_row(
                                        "Show bounding-box overlays",
                                        "Display extracted field geometry over the document preview.",
                                        show_bounding_boxes,
                                        "bounding-box-switch",
                                        SettingsToggle::BoundingBoxes,
                                        view.clone(),
                                        cx,
                                    )),
                                cx,
                            ))
                            .child(settings_card(
                                "Third-Party & Custom Providers",
                                v_flex()
                                    .w_full()
                                    .gap_4()
                                    .child(settings_switch_row(
                                        "Enable third-party providers",
                                        "Allow OCR requests to use configured external providers.",
                                        third_party_providers,
                                        "third-party-providers-switch",
                                        SettingsToggle::ThirdPartyProviders,
                                        view.clone(),
                                        cx,
                                    ))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(provider_summary(&providers, cx)),
                                cx,
                            ))
                            .child(settings_card(
                                "Preprocessing & Quality Thresholds",
                                v_flex()
                                    .w_full()
                                    .gap_4()
                                    .child(number_row(
                                        NumberRowConfig {
                                            title: "Minimum scan resolution",
                                            description: "Reject scans below this resolution before OCR.",
                                            value: format!("{minimum_dpi} DPI"),
                                            decrease_id: "scan-dpi-decrease",
                                            increase_id: "scan-dpi-increase",
                                            setting: NumberSetting::ScanResolution,
                                        },
                                        view.clone(),
                                        cx,
                                    ))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(number_row(
                                        NumberRowConfig {
                                            title: "Confidence warning threshold",
                                            description: "Mark extracted values below this confidence for review.",
                                            value: format_confidence(confidence_threshold),
                                            decrease_id: "confidence-decrease",
                                            increase_id: "confidence-increase",
                                            setting: NumberSetting::ConfidenceThreshold,
                                        },
                                        view.clone(),
                                        cx,
                                    ))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(settings_switch_row(
                                        "Automatic deskew",
                                        "Correct rotation and perspective before recognition.",
                                        auto_deskew,
                                        "auto-deskew-switch",
                                        SettingsToggle::AutoDeskew,
                                        view.clone(),
                                        cx,
                                    )),
                                cx,
                            ))
                            .child(settings_card(
                                "Export & Output Defaults",
                                v_flex()
                                    .w_full()
                                    .gap_4()
                                    .child(choice_row(
                                        "Default output tab",
                                        "Tab shown first after OCR completes.",
                                        output_tab_label(output_tab),
                                        [
                                            ("Plain text", output_tab == OutputTab::PlainText, OutputChoice::OutputPlainText),
                                            ("JSON", output_tab == OutputTab::Json, OutputChoice::OutputJson),
                                        ],
                                        view.clone(),
                                        cx,
                                    ))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(choice_row(
                                        "JSON formatting",
                                        "Choose readable or compact JSON output.",
                                        json_formatting_label(json_formatting),
                                        [
                                            ("Pretty", json_formatting == JsonFormatting::PrettyPrinted, OutputChoice::JsonPretty),
                                            ("Compact", json_formatting == JsonFormatting::Compact, OutputChoice::JsonCompact),
                                        ],
                                        view.clone(),
                                        cx,
                                    ))
                                    .child(Separator::horizontal().w_full().color(cx.theme().border))
                                    .child(settings_switch_row(
                                        "Include bounding-box coordinates",
                                        "Include geometry in exported JSON results.",
                                        include_bounding_boxes,
                                        "include-bounding-boxes-switch",
                                        SettingsToggle::IncludeBoundingBoxes,
                                        view.clone(),
                                        cx,
                                    )),
                                cx,
                            ))
                            .child(settings_card(
                                "Appearance",
                                h_flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(div().app_label_lg().child("Theme"))
                                            .child(
                                                div()
                                                    .app_body_sm()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("Choose Light, Dark, or follow the system preference."),
                                            ),
                                    )
                                    .child(theme_options(theme_preference, view.clone())),
                                cx,
                            ))
                            .child(settings_card(
                                "Workspace Data",
                                v_flex()
                                    .w_full()
                                    .gap_2()
                                    .child(div().app_label_lg().child("History and source documents"))
                                    .child(
                                        div()
                                            .app_body_sm()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("Use the History screen to remove the history projection. Source files and OCR results are retained."),
                                    ),
                                cx,
                            ))
                            .when_some(validation_error, |this, error| {
                                this.child(
                                    div()
                                        .w_full()
                                        .app_body_sm()
                                        .text_color(cx.theme().danger)
                                        .child(error),
                                )
                            }),
                    ),
            )
    }
}

#[derive(Debug, Clone, Copy)]
enum NumberSetting {
    ScanResolution,
    ConfidenceThreshold,
}

struct NumberRowConfig {
    title: &'static str,
    description: &'static str,
    value: String,
    decrease_id: &'static str,
    increase_id: &'static str,
    setting: NumberSetting,
}

#[derive(Debug, Clone, Copy)]
enum OutputChoice {
    OutputPlainText,
    OutputJson,
    JsonPretty,
    JsonCompact,
}

fn settings_card(title: &'static str, content: impl IntoElement, cx: &App) -> impl IntoElement {
    v_flex()
        .w_full()
        .overflow_hidden()
        .app_radius_sm()
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().popover)
        .child(
            div()
                .w_full()
                .bg(cx.theme().group_box)
                .border_b_1()
                .border_color(cx.theme().border)
                .px(px(16.))
                .py(px(12.))
                .child(div().app_headline_md().child(title)),
        )
        .child(v_flex().w_full().gap_4().p(px(16.)).child(content))
}

fn settings_value_row(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    value: String,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(div().app_label_lg().child(title.into()))
                .child(
                    div()
                        .app_body_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(description.into()),
                ),
        )
        .child(div().app_body_sm().child(value))
}

fn theme_options(preference: ThemePreference, view: WeakEntity<SettingsView>) -> impl IntoElement {
    let selected_index = match preference {
        ThemePreference::Light => 0,
        ThemePreference::Dark => 1,
        ThemePreference::System => 2,
    };
    RadioGroup::horizontal("theme-preference")
        .selected_index(Some(selected_index))
        .on_change(move |index, _, cx| {
            let preference = match index {
                0 => ThemePreference::Light,
                1 => ThemePreference::Dark,
                _ => ThemePreference::System,
            };
            let _ = view.update_in(cx, |view, window, cx| {
                view.set_theme(preference, window, cx);
            });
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
    toggle: SettingsToggle,
    view: WeakEntity<SettingsView>,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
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
                    let _ = view.update(cx, |view, cx| view.set_toggle(toggle, *value, cx));
                }),
        )
}

fn language_row(language: Language, view: WeakEntity<SettingsView>, cx: &App) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(div().app_label_lg().child("Language"))
                .child(
                    div()
                        .app_body_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Language used for the application interface and OCR defaults."),
                ),
        )
        .child(
            h_flex()
                .gap_1()
                .child(language_choice(
                    "English",
                    language == Language::English,
                    Language::English,
                    view.clone(),
                ))
                .child(language_choice(
                    "Vietnamese",
                    language == Language::Vietnamese,
                    Language::Vietnamese,
                    view,
                )),
        )
}

fn language_choice(
    label: &'static str,
    active: bool,
    language: Language,
    view: WeakEntity<SettingsView>,
) -> impl IntoElement {
    Button::new(format!("language-choice-{label}"))
        .when(active, |this| this.primary())
        .when(!active, |this| this.outline())
        .app_control_sm()
        .on_click(move |_, _, cx| {
            let _ = view.update(cx, |view, cx| view.set_language(language, cx));
        })
        .child(label)
}

fn provider_summary(providers: &[ProviderSettings], cx: &App) -> impl IntoElement {
    if providers.is_empty() {
        return v_flex()
            .gap_1()
            .child(div().app_label_lg().child("No custom providers configured"))
            .child(
                div()
                    .app_body_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Provider credentials are stored outside settings and are never displayed here."),
            )
            .into_any_element();
    }

    v_flex()
        .gap_2()
        .children(providers.iter().map(|provider| {
            let status = if provider.api_key_configured {
                "API key configured"
            } else {
                "API key not configured"
            };
            settings_value_row(
                provider.name.as_str(),
                status,
                provider.model_id.clone(),
                cx,
            )
        }))
        .into_any_element()
}

fn number_row(
    config: NumberRowConfig,
    view: WeakEntity<SettingsView>,
    cx: &App,
) -> impl IntoElement {
    let NumberRowConfig {
        title,
        description,
        value,
        decrease_id,
        increase_id,
        setting,
    } = config;
    let decrease_view = view.clone();
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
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
            h_flex()
                .items_center()
                .gap_1()
                .child(
                    Button::new(decrease_id)
                        .outline()
                        .app_control_icon_box(constants::app_prelude::AppControlSize::Sm)
                        .app_radius_xs()
                        .on_click(move |_, _, cx| {
                            let _ = decrease_view.update(cx, |view, cx| match setting {
                                NumberSetting::ScanResolution => {
                                    view.change_scan_resolution(false, cx)
                                }
                                NumberSetting::ConfidenceThreshold => {
                                    view.change_confidence_threshold(false, cx)
                                }
                            });
                        })
                        .child("−"),
                )
                .child(
                    div()
                        .min_w(px(88.))
                        .text_center()
                        .app_body_sm()
                        .child(value),
                )
                .child(
                    Button::new(increase_id)
                        .outline()
                        .app_control_icon_box(constants::app_prelude::AppControlSize::Sm)
                        .app_radius_xs()
                        .on_click(move |_, _, cx| {
                            let _ = view.update(cx, |view, cx| match setting {
                                NumberSetting::ScanResolution => {
                                    view.change_scan_resolution(true, cx)
                                }
                                NumberSetting::ConfidenceThreshold => {
                                    view.change_confidence_threshold(true, cx)
                                }
                            });
                        })
                        .child("+"),
                ),
        )
}

fn choice_row(
    title: &'static str,
    description: &'static str,
    value: &'static str,
    choices: [(&'static str, bool, OutputChoice); 2],
    view: WeakEntity<SettingsView>,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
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
            h_flex()
                .gap_1()
                .children(choices.into_iter().map(|(label, active, choice)| {
                    let choice_view = view.clone();
                    Button::new(format!("{title}-{label}"))
                        .when(active, |this| this.primary())
                        .when(!active, |this| this.outline())
                        .app_control_sm()
                        .on_click(move |_, _, cx| {
                            let _ = choice_view.update(cx, |view, cx| match choice {
                                OutputChoice::OutputPlainText => {
                                    view.set_output_tab(OutputTab::PlainText, cx)
                                }
                                OutputChoice::OutputJson => {
                                    view.set_output_tab(OutputTab::Json, cx)
                                }
                                OutputChoice::JsonPretty => {
                                    view.set_json_formatting(JsonFormatting::PrettyPrinted, cx)
                                }
                                OutputChoice::JsonCompact => {
                                    view.set_json_formatting(JsonFormatting::Compact, cx)
                                }
                            });
                        })
                        .child(label)
                }))
                .child(
                    div()
                        .app_body_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(value),
                ),
        )
}

fn model_label(model: RecognitionModel) -> String {
    match model {
        RecognitionModel::InvoiceReceiptV3_2 => "Invoice & Receipt v3.2".to_owned(),
    }
}

fn output_tab_label(tab: OutputTab) -> &'static str {
    match tab {
        OutputTab::PlainText => "Plain text",
        OutputTab::Json => "JSON",
    }
}

fn json_formatting_label(formatting: JsonFormatting) -> &'static str {
    match formatting {
        JsonFormatting::PrettyPrinted => "Pretty",
        JsonFormatting::Compact => "Compact",
    }
}

fn format_confidence(basis_points: u16) -> String {
    format!("{}.{}%", basis_points / 100, basis_points % 100)
}
