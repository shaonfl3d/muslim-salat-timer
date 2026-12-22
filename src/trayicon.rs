//! ট্রে আইকনে পরের নামাজের বাকি সময় এঁকে দেখানো (যেমন 25 = ২৫ মিনিট, 3h = ৩ ঘণ্টা)

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

const SIZE: usize = 32;

/// ৩x৫ পিক্সেল ফন্ট
fn glyph(c: char) -> [u8; 5] {
    match c {
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 1, 1, 1],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        'h' => [4, 4, 7, 5, 5],
        _ => [0; 5],
    }
}

pub fn label(minutes: i64) -> String {
    if minutes < 100 {
        minutes.max(0).to_string()
    } else {
        format!("{}h", (minutes / 60).min(9))
    }
}

pub fn render(text: &str) -> Image {
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(SIZE as u32, SIZE as u32);
    let px = buf.make_mut_slice();
    px.fill(Rgba8Pixel { r: 12, g: 74, b: 62, a: 255 });

    let n = text.chars().count().max(1);
    let scale = (SIZE / (n * 4)).clamp(3, 5);
    let width = n * 3 * scale + (n - 1) * scale;
    let x0 = (SIZE.saturating_sub(width)) / 2;
    let y0 = (SIZE - 5 * scale) / 2;
    for (i, c) in text.chars().enumerate() {
        for (row, bits) in glyph(c).iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) == 0 {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = x0 + i * 4 * scale + col * scale + dx;
                        let y = y0 + row * scale + dy;
                        if x < SIZE && y < SIZE {
                            px[y * SIZE + x] = Rgba8Pixel { r: 255, g: 214, b: 120, a: 255 };
                        }
                    }
                }
            }
        }
    }
    Image::from_rgba8(buf)
}
