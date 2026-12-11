//! Where the picker window goes so the sphere at the centre of its browser
//! arc sits on the pointer, pushed back inside the screen near an edge.

/// Logical size of the picker window; keep in step with tauri.conf.json.
pub const PICKER_SIZE: (f64, f64) = (660.0, 480.0);
/// The arc's centre inside the picker, in logical px; keep in step with
/// `CENTER` in src/lib/Picker.svelte.
pub const ARC_CENTER: (f64, f64) = (48.0, 240.0);

pub struct Area {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Area {
    fn divided(&self, by: f64) -> Area {
        Area { left: self.left / by, top: self.top / by, right: self.right / by, bottom: self.bottom / by }
    }

    /// How far a point lies outside the area; zero inside it.
    fn distance(&self, (x, y): (f64, f64)) -> f64 {
        let dx = (self.left - x).max(0.0).max(x - self.right);
        let dy = (self.top - y).max(0.0).max(y - self.bottom);
        dx.hypot(dy)
    }
}

/// One display: its whole frame and the part not taken by the menu bar, dock
/// or taskbar, plus its scale factor. Tauri reports these in physical pixels;
/// on Windows that is already the pointer's space, and on macOS and Linux
/// `in_points` converts them (and the pointer) to points with a scale of 1.
pub struct Screen {
    pub frame: Area,
    pub work: Area,
    pub scale: f64,
}

/// Converts what Tauri reports on macOS and Linux (X11) into points: there
/// the pointer is points times the primary display's scale and each screen is
/// points times its own scale, so with mixed scales the raw values share no
/// space. Windows reports everything in one physical space and skips this.
pub fn in_points(cursor: (f64, f64), primary_scale: f64, screens: Vec<Screen>) -> ((f64, f64), Vec<Screen>) {
    let screens = screens
        .into_iter()
        .map(|s| Screen { frame: s.frame.divided(s.scale), work: s.work.divided(s.scale), scale: 1.0 })
        .collect();
    ((cursor.0 / primary_scale, cursor.1 / primary_scale), screens)
}

/// The screen under the pointer, or the nearest one when the pointer sits in
/// a gap between screens. A frame owns its left and top edges, so a pointer
/// on an edge two screens share belongs to the screen that starts there (the
/// right or lower one). Tauri's own `monitor_from_point` can't be used: it
/// compares the physical pointer against logical display bounds, so on a
/// Retina Mac it finds nothing near the bottom or right edge, and on Linux it
/// can pick the wrong screen.
pub fn screen_at(cursor: (f64, f64), screens: &[Screen]) -> Option<&Screen> {
    let (x, y) = cursor;
    screens
        .iter()
        .find(|s| s.frame.left <= x && x < s.frame.right && s.frame.top <= y && y < s.frame.bottom)
        .or_else(|| {
            screens
                .iter()
                .min_by(|a, b| a.frame.distance(cursor).total_cmp(&b.frame.distance(cursor)))
        })
}

/// Where the picker goes, and whether it opens leftward. Mirrored, the
/// sphere sits at the right edge of the window and the ring opens to the left.
#[derive(Debug, PartialEq)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub flipped: bool,
}

/// How far a window of width `w` at `x` would hang off the area.
fn overflow(x: f64, w: f64, a: &Area) -> f64 {
    (a.left - x).max(0.0) + (x + w - a.right).max(0.0)
}

/// `cursor` and `area` share one space: points on macOS and Linux, physical
/// pixels on Windows. `scale` converts the logical constants into it.
/// Near the right edge the picker mirrors so the sphere stays on the pointer,
/// but only when the mirrored window fits better.
pub fn picker_origin(cursor: (f64, f64), scale: f64, area: Option<&Area>) -> Placement {
    let (w, h) = (PICKER_SIZE.0 * scale, PICKER_SIZE.1 * scale);
    let normal = cursor.0 - ARC_CENTER.0 * scale;
    let mirrored = cursor.0 - (PICKER_SIZE.0 - ARC_CENTER.0) * scale;
    let y = cursor.1 - ARC_CENTER.1 * scale;
    match area {
        Some(a) => {
            let flipped = overflow(mirrored, w, a) < overflow(normal, w, a);
            let x = if flipped { mirrored } else { normal };
            Placement {
                x: x.clamp(a.left, (a.right - w).max(a.left)),
                y: y.clamp(a.top, (a.bottom - h).max(a.top)),
                flipped,
            }
        }
        None => Placement { x: normal, y, flipped: false },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = Area {
        left: 0.0,
        top: 25.0,
        right: 2000.0,
        bottom: 1200.0,
    };

    fn at(x: f64, y: f64, flipped: bool) -> Placement {
        Placement { x, y, flipped }
    }

    #[test]
    fn centres_the_arc_on_the_pointer() {
        assert_eq!(picker_origin((1000.0, 600.0), 1.0, Some(&SCREEN)), at(952.0, 360.0, false));
    }

    #[test]
    fn scales_the_offset_on_retina_screens() {
        assert_eq!(picker_origin((1000.0, 700.0), 2.0, Some(&SCREEN)), at(680.0, 220.0, false));
    }

    #[test]
    fn mirrors_near_the_right_edge() {
        assert_eq!(picker_origin((1900.0, 600.0), 1.0, Some(&SCREEN)), at(1288.0, 360.0, true));
    }

    #[test]
    fn stays_on_screen_near_the_corners() {
        assert_eq!(picker_origin((5.0, 30.0), 1.0, Some(&SCREEN)), at(0.0, 25.0, false));
        assert_eq!(picker_origin((1995.0, 1195.0), 1.0, Some(&SCREEN)), at(1340.0, 720.0, true));
    }

    fn screen(left: f64, top: f64, width: f64, height: f64, scale: f64) -> Screen {
        let frame = Area { left, top, right: left + width, bottom: top + height };
        let work = Area { left, top: top + 50.0, right: left + width, bottom: top + height };
        Screen { frame, work, scale }
    }

    #[test]
    fn finds_a_scaled_windows_screen_near_its_bottom_right_corner() {
        // Windows works in physical pixels: a 1728x1117 point screen at 2x,
        // listed after a 1x screen to its right. The pointer is past the 2x
        // screen's logical bounds but inside its physical ones.
        let screens = [screen(3456.0, 0.0, 1920.0, 1080.0, 1.0), screen(0.0, 0.0, 3456.0, 2234.0, 2.0)];
        let found = screen_at((3300.0, 2100.0), &screens).map(|s| s.scale);
        assert_eq!(found, Some(2.0));
    }

    #[test]
    fn keeps_the_picker_on_a_scaled_windows_screen_near_the_bottom() {
        let screens = [screen(0.0, 0.0, 3456.0, 2234.0, 2.0)];
        let cursor = (1270.0, 1970.0);
        let Some(found) = screen_at(cursor, &screens) else {
            panic!("no screen found");
        };
        let spot = picker_origin(cursor, found.scale, Some(&found.work));
        assert_eq!(spot, at(1174.0, 1274.0, false));
        assert!(spot.y + PICKER_SIZE.1 * found.scale <= found.work.bottom);
    }

    #[test]
    fn picks_the_screen_holding_the_pointer() {
        let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0), screen(1920.0, 0.0, 3840.0, 2160.0, 2.0)];
        assert_eq!(screen_at((2500.0, 900.0), &screens).map(|s| s.scale), Some(2.0));
        assert_eq!(screen_at((100.0, 900.0), &screens).map(|s| s.scale), Some(1.0));
    }

    #[test]
    fn falls_back_to_the_nearest_screen_in_a_gap() {
        let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0), screen(1920.0, 400.0, 1920.0, 1080.0, 1.5)];
        assert_eq!(screen_at((2500.0, 300.0), &screens).map(|s| s.scale), Some(1.5));
        assert!(screen_at((0.0, 0.0), &[]).is_none());
    }

    // macOS and Linux placement runs in points. A 1728x1117 point Retina
    // laptop as the main display, with a 1920x1080 external display beside
    // or below it.
    #[test]
    fn finds_an_external_display_beside_a_retina_laptop() {
        let screens = [screen(0.0, 0.0, 1728.0, 1117.0, 1.0), screen(1728.0, 0.0, 1920.0, 1080.0, 1.0)];
        let cursor = (3600.0, 1070.0);
        let Some(found) = screen_at(cursor, &screens) else {
            panic!("no screen found");
        };
        assert_eq!(found.frame.left, 1728.0);
        assert_eq!(picker_origin(cursor, found.scale, Some(&found.work)), at(2988.0, 600.0, true));
    }

    #[test]
    fn finds_an_external_display_below_a_retina_laptop() {
        let screens = [screen(0.0, 0.0, 1728.0, 1117.0, 1.0), screen(0.0, 1117.0, 1920.0, 1080.0, 1.0)];
        let found = screen_at((500.0, 1500.0), &screens).map(|s| s.frame.top);
        assert_eq!(found, Some(1117.0));
    }

    #[test]
    fn handles_displays_left_of_and_above_the_main_one() {
        let screens = [
            screen(0.0, 0.0, 1920.0, 1080.0, 1.0),
            screen(-2560.0, 0.0, 2560.0, 1440.0, 1.0),
            screen(0.0, -1080.0, 1920.0, 1080.0, 1.0),
        ];
        let left = screen_at((-10.0, 700.0), &screens);
        assert_eq!(left.map(|s| s.frame.left), Some(-2560.0));
        let Some(above) = screen_at((900.0, -1070.0), &screens) else {
            panic!("no screen found");
        };
        assert_eq!(above.frame.top, -1080.0);
        let spot = picker_origin((900.0, -1070.0), above.scale, Some(&above.work));
        assert_eq!(spot, at(852.0, -1030.0, false));
    }

    /// Places the picker from raw values shaped the way tao reports them on
    /// macOS, and checks it lands whole inside the work area of `expected`.
    fn place_in_points(cursor: (f64, f64), primary: f64, raw: Vec<Screen>, expected: (f64, f64)) -> Placement {
        let (cursor, screens) = in_points(cursor, primary, raw);
        let Some(found) = screen_at(cursor, &screens) else {
            panic!("no screen found");
        };
        assert_eq!((found.frame.left, found.frame.top), expected);
        let spot = picker_origin(cursor, found.scale, Some(&found.work));
        assert!(spot.x >= found.work.left && spot.x + PICKER_SIZE.0 <= found.work.right);
        assert!(spot.y >= found.work.top && spot.y + PICKER_SIZE.1 <= found.work.bottom);
        spot
    }

    #[test]
    fn converts_a_retina_laptop_with_an_external_display_beside_it() {
        // 2x laptop as the main display, 1x external to its right at x=1728
        // points. tao reports each frame in points times its own scale.
        let raw = vec![screen(0.0, 0.0, 3456.0, 2234.0, 2.0), screen(1728.0, 0.0, 1920.0, 1080.0, 1.0)];
        // Pointer at (3600, 1070) points, scaled by the primary's 2x.
        assert_eq!(place_in_points((7200.0, 2140.0), 2.0, raw, (1728.0, 0.0)), at(2988.0, 600.0, true));
    }

    #[test]
    fn converts_a_retina_laptop_with_an_external_display_below_it() {
        let raw = vec![screen(0.0, 0.0, 3456.0, 2234.0, 2.0), screen(0.0, 1117.0, 1920.0, 1080.0, 1.0)];
        // Pointer at (500, 1500) points, scaled by the primary's 2x.
        assert_eq!(place_in_points((1000.0, 3000.0), 2.0, raw, (0.0, 1117.0)), at(452.0, 1260.0, false));
    }

    #[test]
    fn converts_the_bottom_right_corner_of_a_retina_laptop_beside_a_1x_main_display() {
        // 1x external as the main display, 2x laptop to its right at x=1920
        // points, pointer 10 points from the laptop's bottom-right corner.
        let raw = vec![screen(0.0, 0.0, 1920.0, 1080.0, 1.0), screen(3840.0, 0.0, 3456.0, 2234.0, 2.0)];
        let spot = place_in_points((3638.0, 1107.0), 1.0, raw, (1920.0, 0.0));
        assert!(spot.flipped);
    }

    #[test]
    fn gives_a_shared_edge_to_the_screen_it_starts() {
        let stacked = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0), screen(0.0, 1080.0, 1920.0, 1080.0, 1.0)];
        assert_eq!(screen_at((500.0, 1080.0), &stacked).map(|s| s.frame.top), Some(1080.0));
        let side_by_side = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0), screen(1920.0, 0.0, 1920.0, 1080.0, 1.0)];
        assert_eq!(screen_at((1920.0, 500.0), &side_by_side).map(|s| s.frame.left), Some(1920.0));
    }

    #[test]
    fn leaves_the_position_alone_without_screen_bounds() {
        assert_eq!(picker_origin((100.0, 100.0), 1.0, None), at(52.0, -140.0, false));
    }
}
