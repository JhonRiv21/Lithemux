//! Where a page goes, in whole points (PLAN §3H). WebKit's view is placed
//! in whole points: a pane that ends at half a point would leave a line of
//! the window showing at its edge. The page covers the whole area instead,
//! up to the next point.

use lithemux_webview::page::Place;

pub fn in_whole_points(place: Place) -> Place {
    let (left, top) = (place.x.floor(), place.y.floor());
    let (right, bottom) = (
        (place.x + place.width).ceil(),
        (place.y + place.height).ceil(),
    );
    Place {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

/// The point is in the place, edges included.
pub fn contains(place: Place, (x, y): (f64, f64)) -> bool {
    x >= place.x && x <= place.x + place.width && y >= place.y && y <= place.y + place.height
}

pub fn overlaps(a: Place, b: Place) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// Where a tooltip of the workspace falls: gpui draws it under the
/// pointer, a little to its side. Taken wide, so a long label still hides
/// the page it falls on.
pub fn tooltip_area((x, y): (f64, f64)) -> Place {
    Place {
        x: x - 24.0,
        y,
        width: 360.0,
        height: 64.0,
    }
}
