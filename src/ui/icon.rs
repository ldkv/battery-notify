//! Tray icon: the lowest battery level as a number, following the taskbar theme, amber when low and red when critical.
//! An empty battery when no device reports a level.

use tiny_skia::Pixmap;

use crate::core::policy::{BatteryStatus, battery_status};
use crate::core::settings::Settings;

pub const SIZE: u32 = 64;
/// The app icon, a battery in a gear, rendered from its SVG by scripts/render_app_icon.py.
pub const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/app-icon.png");
const LOW_COLOR: Rgb = Rgb(0xff, 0xb9, 0x00); // Windows amber
const CRITICAL_COLOR: Rgb = Rgb(0xe8, 0x11, 0x23); // Windows red
const ON_DARK_COLOR: Rgb = Rgb(0xff, 0xff, 0xff);
const ON_LIGHT_COLOR: Rgb = Rgb(0x1c, 0x1c, 0x1c);
// The icon is drawn in cells of a 16 x 16 grid, the usual size of a tray icon
const GRID: u32 = 16;
const CELL: u32 = SIZE / GRID;
const DIGIT_WIDTH: u32 = 6;
const DIGITS_TOP: u32 = 1;
const BAR_TOP: u32 = 13;
const BAR_HEIGHT: u32 = 2;
const BAR_TRACK_ALPHA: u8 = 80;
/// 6 x 10 cells per digit, one number per row.
#[rustfmt::skip]
#[allow(clippy::unreadable_literal)]
const DIGITS: [[u8; 10]; 10] = [
    [
        0b011110, 0b110011, 0b110011, 0b110011, 0b110011, 0b110011, 0b110011, 0b110011, 0b110011, 0b011110,
    ],
    [
        0b001100, 0b011100, 0b111100, 0b001100, 0b001100, 0b001100, 0b001100, 0b001100, 0b001100, 0b111111,
    ],
    [
        0b011110, 0b110011, 0b000011, 0b000011, 0b000110, 0b001100, 0b011000, 0b110000, 0b110000, 0b111111,
    ],
    [
        0b011110, 0b110011, 0b000011, 0b000011, 0b001110, 0b000011, 0b000011, 0b000011, 0b110011, 0b011110,
    ],
    [
        0b000110, 0b001110, 0b011110, 0b010110, 0b110110, 0b110110, 0b111111, 0b000110, 0b000110, 0b000110,
    ],
    [
        0b111111, 0b110000, 0b110000, 0b111110, 0b110011, 0b000011, 0b000011, 0b000011, 0b110011, 0b011110,
    ],
    [
        0b011110, 0b110011, 0b110000, 0b110000, 0b111110, 0b110011, 0b110011, 0b110011, 0b110011, 0b011110,
    ],
    [
        0b111111, 0b000011, 0b000011, 0b000110, 0b000110, 0b001100, 0b001100, 0b011000, 0b011000, 0b011000,
    ],
    [
        0b011110, 0b110011, 0b110011, 0b110011, 0b011110, 0b110011, 0b110011, 0b110011, 0b110011, 0b011110,
    ],
    [
        0b011110, 0b110011, 0b110011, 0b110011, 0b110011, 0b011111, 0b000011, 0b000011, 0b110011, 0b011110,
    ],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// Straight (not premultiplied) RGBA pixels, `SIZE` x `SIZE`.
pub struct IconImage {
    pub rgba: Vec<u8>,
}

impl IconImage {
    /// Fill a rectangle of grid cells: left, top, width, height.
    fn fill(&mut self, [left, top, width, height]: [u32; 4], Rgb(red, green, blue): Rgb, alpha: u8) {
        for y in top * CELL..(top + height) * CELL {
            for x in left * CELL..(left + width) * CELL {
                let pixel = ((y * SIZE + x) * 4) as usize;
                self.rgba[pixel..pixel + 4].copy_from_slice(&[red, green, blue, alpha]);
            }
        }
    }

    pub fn alpha(&self, x: u32, y: u32) -> u8 {
        self.rgba[((y * SIZE + x) * 4 + 3) as usize]
    }
}

pub fn icon_color(level: Option<u8>, settings: &Settings, dark_background: bool) -> Rgb {
    match battery_status(level, settings) {
        BatteryStatus::Low => LOW_COLOR,
        BatteryStatus::Critical => CRITICAL_COLOR,
        BatteryStatus::Normal if dark_background => ON_DARK_COLOR,
        BatteryStatus::Normal => ON_LIGHT_COLOR,
    }
}

/// Tray icon for the lowest battery level, None when no device reports one.
pub fn tray_image(level: Option<u8>, settings: &Settings, dark_background: bool) -> IconImage {
    let mut image = IconImage { rgba: vec![0; (SIZE * SIZE * 4) as usize] };
    let color = icon_color(level, settings, dark_background);
    match level {
        Some(level) => draw_level(&mut image, level, color),
        None => draw_empty_battery(&mut image, color),
    }
    image
}

/// The level as a number above a bar filled up to it.
fn draw_level(image: &mut IconImage, level: u8, color: Rgb) {
    let level = u32::from(level.min(100));
    // Left column of each digit
    let digits = match level {
        100 => vec![(0, 3), (0, 10)],
        10.. => vec![(level / 10, 1), (level % 10, 9)],
        _ => vec![(level, 5)],
    };
    if level == 100 {
        image.fill([0, DIGITS_TOP, 2, 10], color, 255); // a narrow 1, for the three digits to fit
    }
    for (digit, left) in digits {
        for (y, row) in (DIGITS_TOP..).zip(DIGITS[digit as usize]) {
            for x in (0..DIGIT_WIDTH).filter(|x| row >> (DIGIT_WIDTH - 1 - x) & 1 == 1) {
                image.fill([left + x, y, 1, 1], color, 255);
            }
        }
    }

    image.fill([0, BAR_TOP, GRID, BAR_HEIGHT], color, BAR_TRACK_ALPHA);
    // Rounded up, so that only an empty battery has an empty bar
    image.fill([0, BAR_TOP, (level * GRID).div_ceil(100), BAR_HEIGHT], color, 255);
}

fn draw_empty_battery(image: &mut IconImage, color: Rgb) {
    // Top, bottom, left and right sides, without the corners to round them, then the terminal
    for cells in [[1, 4, 12, 1], [1, 11, 12, 1], [0, 5, 1, 6], [13, 5, 1, 6], [14, 6, 2, 4]] {
        image.fill(cells, color, 255);
    }
}

/// The app icon as straight RGBA pixels, for windows.
pub fn app_icon() -> Option<egui::IconData> {
    let pixmap = Pixmap::decode_png(APP_ICON_PNG).ok()?;
    let rgba = pixmap.pixels().iter().flat_map(|pixel| straight_rgba(*pixel)).collect();
    Some(egui::IconData { rgba, width: pixmap.width(), height: pixmap.height() })
}

fn straight_rgba(pixel: tiny_skia::PremultipliedColorU8) -> [u8; 4] {
    let color = pixel.demultiply();
    [color.red(), color.green(), color.blue(), color.alpha()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        let settings = Settings { low_threshold: 20, critical_threshold: 10, ..Settings::default() };
        for (dark, theme_color) in [(true, ON_DARK_COLOR), (false, ON_LIGHT_COLOR)] {
            assert_eq!(icon_color(Some(80), &settings, dark), theme_color);
            assert_eq!(icon_color(None, &settings, dark), theme_color);
            assert_eq!(icon_color(Some(15), &settings, dark), LOW_COLOR);
            assert_eq!(icon_color(Some(5), &settings, dark), CRITICAL_COLOR);
        }
    }

    #[test]
    fn level_is_shown_as_a_number_and_a_bar() {
        let render = |level| tray_image(Some(level), &Settings::default(), true);
        // Filled columns of the bar
        let bar = |level| (0..GRID).filter(|x| render(level).alpha(x * CELL, BAR_TOP * CELL) == 255).count();
        assert_eq!([0, 1, 50, 99, 100].map(bar), [0, 1, 8, 16, 16]);

        let icons: Vec<_> = (0..=100).map(|level| render(level).rgba).collect();
        for (level, icon) in icons.iter().enumerate() {
            assert!(!icons[..level].contains(icon), "{level} looks like a lower level");
        }
    }

    #[test]
    fn no_level_is_an_empty_battery() {
        let icon = tray_image(None, &Settings::default(), true);
        assert_eq!(icon.alpha(SIZE / 2, SIZE / 2), 0);
        assert_eq!(icon.alpha(0, SIZE / 2), 255);
    }

    #[test]
    fn app_icon() {
        let icon = super::app_icon().unwrap();
        assert_eq!((icon.width, icon.height), (256, 256));
    }
}
