//! Controller và view settings cho provider, model, API key và queue OCR. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use gpui_kit::component::{
    Disableable as _,
    button::Button,
    setting::{NumberFieldOptions, SettingField, SettingGroup, SettingItem, SettingPage},
    v_flex,
};
use gpui_kit::{App, ParentElement as _, SharedString, Styled as _};
use ocr::SUPPORTED_OCR_MODELS;

use crate::settings::settings_controller;

// Hàm `number_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `number_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn number_text(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

/// Hàm `page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub(crate) fn page(cx: &App) -> SettingPage {
    let entity = settings_controller(cx);
    let controller = entity.read(cx);
    let disabled = controller.disabled();
    SettingPage::new("OCR")
        .resettable(true)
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
                        ).default_value(SharedString::from(SUPPORTED_OCR_MODELS[0].0)),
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
