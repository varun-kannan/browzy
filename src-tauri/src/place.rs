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

/// All values are physical pixels; `scale` converts the logical constants.
pub fn picker_origin(cursor: (f64, f64), scale: f64, area: Option<&Area>) -> (f64, f64) {
    let (w, h) = (PICKER_SIZE.0 * scale, PICKER_SIZE.1 * scale);
    let x = cursor.0 - ARC_CENTER.0 * scale;
    let y = cursor.1 - ARC_CENTER.1 * scale;
    match area {
        Some(a) => (
            x.clamp(a.left, (a.right - w).max(a.left)),
            y.clamp(a.top, (a.bottom - h).max(a.top)),
        ),
        None => (x, y),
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

    #[test]
    fn centres_the_arc_on_the_pointer() {
        assert_eq!(picker_origin((1000.0, 600.0), 1.0, Some(&SCREEN)), (952.0, 360.0));
    }

    #[test]
    fn scales_the_offset_on_retina_screens() {
        assert_eq!(picker_origin((1000.0, 700.0), 2.0, Some(&SCREEN)), (680.0, 220.0));
    }

    #[test]
    fn stays_on_screen_near_the_corners() {
        assert_eq!(picker_origin((5.0, 30.0), 1.0, Some(&SCREEN)), (0.0, 25.0));
        assert_eq!(picker_origin((1995.0, 1195.0), 1.0, Some(&SCREEN)), (1340.0, 720.0));
    }

    #[test]
    fn leaves_the_position_alone_without_screen_bounds() {
        assert_eq!(picker_origin((100.0, 100.0), 1.0, None), (52.0, -140.0));
    }
}
