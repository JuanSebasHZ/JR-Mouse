//! Small shared mark for the editor and notification area.
pub const SIDE: usize = 32;

pub fn rgba() -> [u8; SIDE * SIDE * 4] {
    let mut image = [0; SIDE * SIDE * 4];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let rounded_box =
                |left: usize, right: usize, top: usize, bottom: usize, radius: usize| {
                    let dx = x.abs_diff(x.clamp(left, right));
                    let dy = y.abs_diff(y.clamp(top, bottom));
                    dx * dx + dy * dy <= radius * radius
                };
            let color = if rounded_box(12, 19, 10, 20, 5)
                && (!rounded_box(12, 19, 10, 20, 3)
                    || ((15..=16).contains(&x) && (8..=16).contains(&y)))
            {
                [255, 84, 103, 255]
            } else if rounded_box(8, 23, 8, 23, 7) {
                [25, 27, 32, 255]
            } else {
                [0; 4]
            };
            let offset = (y * SIDE + x) * 4;
            image[offset..offset + 4].copy_from_slice(&color);
        }
    }
    image
}
