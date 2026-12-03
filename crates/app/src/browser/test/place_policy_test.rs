//! PLAN §3H: «`set_bounds` redondea a puntos enteros: se compensa para que
//! no quede una línea de 0,5 pt».

use lithemux_webview::page::Place;

use crate::browser::place_policy::{contains, in_whole_points, overlaps, tooltip_area};

fn place(x: f64, y: f64, width: f64, height: f64) -> Place {
    Place {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn the_page_covers_its_whole_area_in_whole_points() {
    let placed = in_whole_points(place(10.5, 20.25, 100.4, 50.6));
    assert_eq!(placed, place(10.0, 20.0, 101.0, 51.0));
    for (x, y, width, height) in [(0.3, 0.7, 99.9, 33.3), (251.5, 30.5, 400.5, 600.5)] {
        let placed = in_whole_points(place(x, y, width, height));
        assert!(placed.x <= x && placed.y <= y);
        assert!(placed.x + placed.width >= x + width);
        assert!(placed.y + placed.height >= y + height);
        assert_eq!(placed.width.fract(), 0.0);
        assert_eq!(placed.height.fract(), 0.0);
    }
}

#[test]
fn an_area_already_in_whole_points_is_left_as_it_is() {
    let whole = place(12.0, 40.0, 300.0, 200.0);
    assert_eq!(in_whole_points(whole), whole);
}

#[test]
fn a_point_is_in_a_place_up_to_its_edges() {
    let area = place(10.0, 20.0, 100.0, 50.0);
    assert!(contains(area, (10.0, 20.0)));
    assert!(contains(area, (110.0, 70.0)));
    assert!(!contains(area, (9.0, 30.0)));
    assert!(!contains(area, (50.0, 71.0)));
}

#[test]
fn two_places_overlap_only_when_they_share_area() {
    let area = place(10.0, 20.0, 100.0, 50.0);
    assert!(overlaps(area, place(100.0, 60.0, 50.0, 50.0)));
    assert!(!overlaps(area, place(111.0, 20.0, 50.0, 50.0)));
    assert!(!overlaps(area, place(10.0, 71.0, 50.0, 50.0)));
}

// The tooltip is drawn under the pointer: its area starts there.
#[test]
fn a_tooltip_is_taken_to_be_under_the_pointer() {
    let area = tooltip_area((300.0, 40.0));
    assert!(contains(area, (300.0, 50.0)));
    assert!(!contains(area, (300.0, 10.0)));
}
