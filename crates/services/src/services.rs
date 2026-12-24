use std::sync::Arc;
use gpui_kit::*;
use ocr::{
    OcrQueue,
    QueueConfig,
};
use settings::AppSettings;

pub struct Services {
    ocr: Entity<OCRService>
}

pub struct OCRService {
    queue: OcrQueue,
}

impl Global for Services {}
impl Services {
    pub fn ocr(&self) -> Entity<OCRService> {
        self.ocr.clone()
    }
}

impl OCRService {
    pub fn new(queue_config: QueueConfig) -> Self {
        Self {
            queue: OcrQueue::new(queue_config)
        }
    }

    pub fn queue(&self) -> &OcrQueue { &self.queue }
}

pub fn initialize_services(window: &mut Window, cx: &mut App) {
    if cx.has_global::<Services> () {
        return;
    }


    // if let Some(settings) = cx.try_global::<AppSettings>() {
    //     let ocr = cx.new(|| { OCRService::new(settings.ocr.queue_config()) });
    //     cx.set_global(Services { ocr })
    // } else {
    //     panic!("AppSettings global chưa được khởi tạo")
    // }
    // đoạn này lỗi compile vì settings life-time gắn chặt với cx.try_global(&cx) --> immutable borrow
    // tại sao ? vì settings đang trỏ về AppSettings - một vùng nhớ trong cx
    // việc cho phép mutable borrow khi settings chưa chết sẽ xảy ra việc vùng nhớ mà settings trỏ tới có khả năng hỏng
    // --> việc đọc và sử dụng settings sau đó có khả năng crashed

    let config = cx.try_global::<AppSettings>().expect("AppSettings global chưa được khởi tạo").ocr.queue_config();
    let ocr = cx.new(|_| { OCRService::new(config) });
    cx.set_global(Services { ocr })
}