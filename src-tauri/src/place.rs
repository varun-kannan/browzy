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

/// All values are physical pixels; `scale` converts the logical constants.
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

    #[test]
    fn leaves_the_position_alone_without_screen_bounds() {
        assert_eq!(picker_origin((100.0, 100.0), 1.0, None), at(52.0, -140.0, false));
    }
}
