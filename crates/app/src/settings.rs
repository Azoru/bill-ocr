use gpui_kit::*;
use gpui_kit::component::{
    Sizable as _,
    Disableable as _,
    button::{Button, ButtonGroup, ButtonVariants as _},
    v_flex
};

use gpui_kit::component::setting::{Settings, SettingPage, SettingGroup, SettingItem, SettingField};

use settings::{AppSettings, settings_controller};

/// Hàm `settings_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `settings_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub(crate) fn settings_page(cx: &App) -> impl IntoElement {
    let entity = settings_controller(cx);
    let controller = entity.read(cx);
    let disabled = controller.disabled();
    let message = controller.message().clone();
    v_flex()
        .size_full()
        .min_h_0()
        .min_w_0()
        .child(
            div().flex_1().min_h_0().min_w_0().child(
                Settings::new("app-settings-view")
                    .searchable(false)
                    .with_size(AppSettings::global(cx).density.size())
                    .page(crate::appearance::page(cx))
                    .page(crate::ocr_settings::page(cx)),
            ),
        )
        .child(
            v_flex().flex_shrink_0().p_3().gap_2().child(message).child(
                Button::new("settings-apply")
                    .primary()
                    .label("Apply")
                    .disabled(disabled)
                    .on_click(|_, window, cx| {
                        settings_controller(cx).update(cx, |this, cx| this.apply(window, cx));
                    }),
            ),
        )
}
