//! Draw at the shell's small-icon size, independently of the widescreen app icon.
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const BACK: u32 = 0xff8cadff;
const SCREEN: u32 = 0xff101930;
const FRONT: u32 = 0xff50ead3;
const POWER: u32 = 0xffd4fff1;

// Snap the screen offsets to whole pixels before centring the switch, so
// fractional scaling (e.g. 125%) cannot give the ring unequal sides.
fn pixel(x: f32, y: f32, size: f32) -> u32 {
    let scale = size / 16.;
    let left = (2. * scale).round();
    let top = (3. * scale).round();
    let width = size - left;
    let height = size - top;
    let stroke = (1.15 * scale).round();
    let bezel = |x: f32, y: f32, colour| {
        let edge = x.min(width - x);
        let end = y.min(height - y);
        if edge < 0. || end < 0. || edge + end < 1.7 * scale {
            None
        } else if edge.min(end) < stroke || edge + end < 2.7 * scale {
            Some(colour)
        } else {
            Some(SCREEN)
        }
    };
    let dx = (x - left - width / 2.).abs() / scale;
    let dy = (y - top - height / 2.) / scale;
    let ring = (2.5..4.5).contains(&dx.hypot(dy)) && (dy >= 0. || dx >= 2.35);
    if ring || (dx < 1. && (-4.5..=0.5).contains(&dy)) {
        POWER
    } else {
        bezel(x - left, y - top, FRONT)
            .or_else(|| bezel(x, y, BACK))
            .unwrap_or(0)
    }
}

fn resource(size: usize) -> Vec<u32> {
    // RT_ICON: BITMAPINFOHEADER, bottom-up BGRA pixels, then a DWORD-aligned
    // monochrome transparency mask. Both bitmaps count towards biHeight.
    let stride = size.div_ceil(32);
    let mut data = vec![0; 10 + size * (size + stride)];
    data[..4].copy_from_slice(&[40, size as u32, 2 * size as u32, (32 << 16) | 1]);
    let (pixels, mask) = data[10..].split_at_mut(size * size);
    for row in 0..size {
        for x in 0..size {
            let colour = pixel(x as f32 + 0.5, (size - row) as f32 - 0.5, size as f32);
            pixels[row * size + x] = colour;
            if colour == 0 {
                mask[row * stride + x / 32] |= (1u32 << (31 - x % 32)).to_be();
            }
        }
    }
    data
}

pub(super) struct TrayIcon(pub(super) HICON);

impl TrayIcon {
    pub(super) fn new() -> Option<Self> {
        let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
        Self::at_size(size.clamp(16, 128))
    }

    fn at_size(size: i32) -> Option<Self> {
        let data = resource(size as usize);
        // SAFETY: data is DWORD-aligned and alive throughout the call. Without
        // LR_SHARED the returned handle belongs to us.
        let handle = unsafe {
            CreateIconFromResourceEx(
                data.as_ptr().cast(),
                size_of_val(data.as_slice()) as u32,
                1,
                0x00030000,
                size,
                size,
                LR_DEFAULTCOLOR,
            )
        };
        (!handle.is_null()).then(|| Self(handle))
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe { DestroyIcon(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_tray_sizes_fill_every_row_and_column() {
        for size in [16, 20, 24, 28, 32, 40, 48, 64, 80] {
            let _icon = TrayIcon::at_size(size).expect("Windows should accept the icon");
            let n = size as usize;
            let data = resource(n);
            let pixels = &data[10..10 + n * n];
            for i in 0..n {
                assert!((0..n).any(|j| pixels[i * n + j] != 0));
                assert!((0..n).any(|j| pixels[j * n + i] != 0));
            }
            for colour in [BACK, SCREEN, FRONT, POWER, 0] {
                assert!(pixels.contains(&colour));
            }
        }
    }

    #[test]
    fn power_symbol_is_symmetric_and_clear_of_the_bezel() {
        for size in [16, 20, 24, 28, 32, 40, 48, 64, 80] {
            let left = (size as f32 / 8.).round() as usize;
            let data = resource(size);
            let pixels = &data[10..10 + size * size];
            for (i, &colour) in pixels.iter().enumerate() {
                if colour == POWER {
                    let x = i % size;
                    assert_eq!(pixels[i - x + left + size - 1 - x], POWER);
                    for neighbour in [i - 1, i + 1, i - size, i + size] {
                        assert!(
                            matches!(pixels[neighbour], SCREEN | POWER),
                            "{size}px at {i}"
                        );
                    }
                }
            }
        }
    }
}
