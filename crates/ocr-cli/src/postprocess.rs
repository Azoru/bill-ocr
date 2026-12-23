//! Các phép xử lý component nhị phân và quy đổi bounding box. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::collections::VecDeque;

/// Kiểu `BinaryComponent` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `BinaryComponent` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BinaryComponent {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub score: f32,
}

/// Hàm `resize_for_detection` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `resize_for_detection` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn resize_for_detection(width: u32, height: u32, max_side: u32) -> (u32, u32) {
    let largest = width.max(height);
    if largest <= max_side {
        return (width, height);
    }
    let scale = max_side as f32 / largest as f32;
    (
        (width as f32 * scale).round().max(1.0) as u32,
        (height as f32 * scale).round().max(1.0) as u32,
    )
}

/// Hàm `map_box_to_original` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `map_box_to_original` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn map_box_to_original(
    points: [[f32; 2]; 4],
    scale_x: f32,
    scale_y: f32,
    original_width: u32,
    original_height: u32,
) -> [[f32; 2]; 4] {
    let max_x = original_width as f32;
    let max_y = original_height as f32;
    points.map(|[x, y]| {
        [
            (x / scale_x).clamp(0.0, max_x),
            (y / scale_y).clamp(0.0, max_y),
        ]
    })
}

/// Hàm `components_from_probability_map` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `components_from_probability_map` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn components_from_probability_map(
    values: &[f32],
    width: usize,
    height: usize,
    threshold: f32,
) -> Vec<BinaryComponent> {
    if width == 0 || height == 0 || values.len() != width * height {
        return Vec::new();
    }
    let mut visited = vec![false; values.len()];
    let mut components = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if visited[index] || values[index] < threshold {
                continue;
            }
            visited[index] = true;
            let mut queue = VecDeque::from([(x, y)]);
            let mut x0 = x;
            let mut y0 = y;
            let mut x1 = x;
            let mut y1 = y;
            let mut sum = 0.0;
            let mut count = 0usize;
            while let Some((cx, cy)) = queue.pop_front() {
                let value = values[cy * width + cx];
                sum += value;
                count += 1;
                x0 = x0.min(cx);
                y0 = y0.min(cy);
                x1 = x1.max(cx);
                y1 = y1.max(cy);
                for (nx, ny) in [
                    (cx.wrapping_sub(1), cy),
                    (cx + 1, cy),
                    (cx, cy.wrapping_sub(1)),
                    (cx, cy + 1),
                    (cx.wrapping_sub(1), cy.wrapping_sub(1)),
                    (cx + 1, cy.wrapping_sub(1)),
                    (cx.wrapping_sub(1), cy + 1),
                    (cx + 1, cy + 1),
                ] {
                    if nx >= width || ny >= height {
                        continue;
                    }
                    let next = ny * width + nx;
                    if !visited[next] && values[next] >= threshold {
                        visited[next] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
            components.push(BinaryComponent {
                x0,
                y0,
                x1,
                y1,
                score: sum / count as f32,
            });
        }
    }
    components
}

/// Hàm `component_to_box` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `component_to_box` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn component_to_box(component: BinaryComponent) -> [[f32; 2]; 4] {
    [
        [component.x0 as f32, component.y0 as f32],
        [(component.x1 + 1) as f32, component.y0 as f32],
        [(component.x1 + 1) as f32, (component.y1 + 1) as f32],
        [component.x0 as f32, (component.y1 + 1) as f32],
    ]
}
