use gpui_kit::component::{
    Disableable as _,
    button::Button,
    setting::{NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage},
    v_flex,
};
use gpui_kit::{App, ParentElement as _, SharedString, Styled as _};
use ocr::SUPPORTED_OCR_MODELS;

use crate::settings::settings_controller;

fn number_text(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

pub(crate) fn page(cx: &App) -> SettingPage {
    let entity = settings_controller(cx);
    let controller = entity.read(cx);
    let disabled = controller.disabled();
    SettingPage::new("OCR")
        .resettable(false)
        .description("Provider và giới hạn OCR — chưa kết nối API thật")
        .group(
            SettingGroup::new()
                .title("Provider")
                .item(SettingItem::render(|_, _, _| {
                    v_flex().gap_2().child("Provider: DeepInfra").child(
                        Button::new("ocr-provider-openrouter")
                            .label("OpenRouter — chưa hỗ trợ")
                            .disabled(true),
                    )
                }))
                .item(
                    SettingItem::new(
                        "Model",
                        SettingField::dropdown(
                            SUPPORTED_OCR_MODELS
                                .iter()
                                .map(|(label, value)| {
                                    (SharedString::from(*value), SharedString::from(*label))
                                })
                                .collect(),
                            |cx| {
                                SharedString::from(
                                    settings_controller(cx).read(cx).draft().model().to_owned(),
                                )
                            },
                            |value: SharedString, cx| {
                                settings_controller(cx).update(cx, |this, cx| {
                                    this.edit(|draft| draft.set_model(&value), cx)
                                });
                            },
                        ),
                    )
                    .disabled(disabled),
                )
                .item(
                    SettingItem::new(
                        "API key",
                        SettingField::input(
                            |cx| {
                                SharedString::from(
                                    settings_controller(cx)
                                        .read(cx)
                                        .draft()
                                        .api_key_display()
                                        .to_owned(),
                                )
                            },
                            |value: SharedString, cx| {
                                settings_controller(cx).update(cx, |this, cx| {
                                    this.edit(|draft| draft.set_api_key_input(&value), cx)
                                });
                            },
                        ),
                    )
                    .disabled(disabled),
                ),
        )
        .group(
            SettingGroup::new()
                .title("Service")
                .item(
                    SettingItem::new(
                        "Concurrency",
                        SettingField::number_input(
                            NumberFieldOptions {
                                min: 0.0,
                                max: usize::MAX as f64,
                                step: 1.0,
                            },
                            |cx| {
                                settings_controller(cx)
                                    .read(cx)
                                    .draft()
                                    .concurrency()
                                    .parse::<f64>()
                                    .unwrap_or_default()
                            },
                            |value: f64, cx| {
                                settings_controller(cx).update(cx, |this, cx| {
                                    this.edit(
                                        |draft| draft.set_concurrency(&number_text(value)),
                                        cx,
                                    )
                                });
                            },
                        ),
                    )
                    .disabled(disabled),
                )
                .item(
                    SettingItem::new(
                        "Requests/phút",
                        SettingField::number_input(
                            NumberFieldOptions {
                                min: 0.0,
                                max: usize::MAX as f64,
                                step: 1.0,
                            },
                            |cx| {
                                settings_controller(cx)
                                    .read(cx)
                                    .draft()
                                    .requests_per_minute()
                                    .parse::<f64>()
                                    .unwrap_or_default()
                            },
                            |value: f64, cx| {
                                settings_controller(cx).update(cx, |this, cx| {
                                    this.edit(
                                        |draft| draft.set_requests_per_minute(&number_text(value)),
                                        cx,
                                    )
                                });
                            },
                        ),
                    )
                    .disabled(disabled),
                ),
        )
}
