use gpui_kit::Styled as _;
use gpui_kit::TaskExt as _;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious, CarouselState,
};
use gpui_kit::component::{ActiveTheme as _, h_flex, label::Label, v_flex};
use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Window, WindowOptions, div, init, open_window,
};

const SLIDES: [&str; 3] = ["Báo cáo tháng", "Hóa đơn đầu vào", "Tổng hợp chi phí"];

pub struct CarouselExperiment {
    carousel: Entity<CarouselState>,
}

impl CarouselExperiment {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            carousel: cx.new(|_| CarouselState::new(SLIDES.len())),
        }
    }
}

impl Render for CarouselExperiment {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let carousel = &self.carousel;

        v_flex()
            .id("carousel-experiment")
            .test_support()
            .size_full()
            .items_center()
            .justify_center()
            .p_8()
            .child(
                v_flex()
                    .id("carousel-example")
                    .test_support()
                    .w_full()
                    .max_w_96()
                    .gap_4()
                    .items_center()
                    .child(Label::new("Carousel"))
                    .child(
                        h_flex()
                            .id("carousel-controls-row")
                            .w_full()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .id("carousel-previous-slot")
                                    .test_support()
                                    .relative()
                                    .flex_1()
                                    .min_h_24()
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .child(CarouselPrevious::new(carousel)),
                            )
                            .child(
                                div()
                                    .id("carousel-content-slot")
                                    .test_support()
                                    .relative()
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_24()
                                    .child(
                                        Carousel::new("carousel", carousel)
                                            .accessibility_label("Thẻ báo cáo")
                                            .w_full()
                                            .child(CarouselContent::new(carousel).children(
                                                SLIDES.iter().enumerate().map(|(index, title)| {
                                                    CarouselItem::new(
                                                        ("carousel-item", index),
                                                        index,
                                                        carousel,
                                                    )
                                                    .child(
                                                        div()
                                                            .id(("carousel-slide", index))
                                                            .test_support()
                                                            .w_full()
                                                            .min_h_24()
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded_lg()
                                                            .border_1()
                                                            .border_color(cx.theme().border)
                                                            .child(Label::new(SharedString::from(
                                                                *title,
                                                            ))),
                                                    )
                                                }),
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .id("carousel-next-slot")
                                    .test_support()
                                    .relative()
                                    .flex_1()
                                    .min_h_24()
                                    .flex()
                                    .items_center()
                                    .justify_start()
                                    .child(CarouselNext::new(carousel)),
                            ),
                    ),
            )
    }
}

fn window_options() -> WindowOptions {
    WindowOptions::default()
}

fn open_experiment(cx: &mut App) {
    open_window(window_options(), cx, |_, cx| {
        cx.new(CarouselExperiment::new)
    })
    .detach_and_log_err(cx);
}

fn main() {
    gpui_kit::application().run(|cx| {
        init(cx);
        open_experiment(cx);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::TestAppContext;
    use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};

    fn open_test_experiment(
        cx: &mut TestAppContext,
    ) -> (
        gpui_kit::WindowHandle<CarouselExperiment>,
        Entity<CarouselExperiment>,
    ) {
        cx.update(init);
        let handle = cx.add_window(|_, cx| CarouselExperiment::new(cx));
        let view = handle
            .root(cx)
            .expect("production view should be available");
        (handle, view)
    }

    #[gpui_kit::test]
    fn production_carousel_exposes_centered_content_and_symmetric_slots(cx: &mut TestAppContext) {
        let (handle, _) = open_test_experiment(cx);
        cx.update_window(*handle, |_, window, cx| {
            window.render_frame(cx);
            for id in [
                "carousel-example",
                "carousel-previous-slot",
                "carousel-next-slot",
            ] {
                assert!(window.find(id).visible(), "missing visible element {id}");
            }
            assert!(window.find(("carousel-slide", 0usize)).visible());
            let previous = window.find("carousel-previous-slot").bounds();
            let content = window.find("carousel-content-slot").bounds();
            let next = window.find("carousel-next-slot").bounds();
            assert!((previous.size.width - content.size.width).abs() <= gpui_kit::px(1.));
            assert!((content.size.width - next.size.width).abs() <= gpui_kit::px(1.));
            assert!(previous.bottom() >= content.top());
            assert!(next.bottom() >= content.top());
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn production_carousel_buttons_are_observable_and_next_changes_state(cx: &mut TestAppContext) {
        let (handle, view) = open_test_experiment(cx);
        cx.update_window(*handle, |_, window, cx| {
            window.render_frame(cx);
            let previous = window.find_by_label("Previous slide");
            let next = window.find_by_label("Next slide");
            assert!(previous.disabled() == Some(true));
            assert_ne!(next.disabled(), Some(true));
            let next_id = (
                gpui_kit::ElementId::from(("carousel-control", view.read(cx).carousel.entity_id())),
                "next",
            );
            window.click(next_id, cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).carousel.read(cx).selected_index(), Some(1));
            assert_ne!(
                window.find_by_label("Previous slide").disabled(),
                Some(true)
            );
        })
        .unwrap();
    }
}
