//! On-screen touch controls: layout, hit tests, stick and button release.

use purrsuit::input::{pause_rect, touch_buttons, Input, STICK_R, T_CLOCKOUT, T_MEOW, T_PAUSE, T_POUNCE, T_SPRINT};

const VW: f64 = 1280.0;
const VH: f64 = 720.0;

fn centre(slot: usize) -> (f64, f64) {
    let b = touch_buttons(VW, VH).into_iter().find(|b| b.0 == slot).unwrap();
    (b.1, b.2)
}

#[test]
fn buttons_fit_on_screen_and_do_not_overlap() {
    for (w, h) in [(1280.0, 720.0), (640.0, 360.0), (1920.0, 1080.0)] {
        let bs = touch_buttons(w, h);
        for b in &bs {
            assert!(b.1 - b.3 >= 0.0 && b.1 + b.3 <= w && b.2 - b.3 >= 0.0 && b.2 + b.3 <= h, "{} off screen at {w}x{h}", b.4);
        }
        for i in 0..bs.len() {
            for j in i + 1..bs.len() {
                let d = (bs[i].1 - bs[j].1).hypot(bs[i].2 - bs[j].2);
                assert!(d >= bs[i].3 + bs[j].3, "{} overlaps {}", bs[i].4, bs[j].4);
            }
        }
        let (px, py, pw, ph) = pause_rect(w, h);
        assert!(px >= 0.0 && py >= 0.0 && px + pw <= w && py + ph <= h);
    }
}

#[test]
fn stick_moves_the_cat_and_recentres_on_release() {
    let mut i = Input::default();
    i.touch.down(1, 200.0, 500.0, VW, VH, false, None);
    i.touch.moved(1, 200.0 + STICK_R * 3.0, 500.0);
    let (x, y, m) = i.axis();
    assert!((x - 1.0).abs() < 1e-9 && y.abs() < 1e-9 && (m - 1.0).abs() < 1e-9);
    i.touch.up(1);
    assert_eq!(i.axis(), (0.0, 0.0, 0.0));
}

#[test]
fn right_side_away_from_buttons_does_not_start_the_stick() {
    let mut i = Input::default();
    i.touch.down(1, VW * 0.7, 200.0, VW, VH, false, None);
    assert!(i.touch.stick.is_none());
}

#[test]
fn buttons_hold_and_tap() {
    let mut i = Input::default();
    let (sx, sy) = centre(T_SPRINT);
    i.touch.down(5, sx, sy, VW, VH, false, None);
    assert!(i.act_sprint());
    let (px, py) = centre(T_POUNCE);
    i.touch.down(6, px, py, VW, VH, false, None);
    assert!(i.tap_pounce());
    i.end_frame();
    assert!(!i.tap_pounce(), "a tap lasts one frame");
    assert!(i.act_sprint(), "sprint stays held");
    i.touch.up(5);
    assert!(!i.act_sprint());
    let (mx, my) = centre(T_MEOW);
    i.touch.down(7, mx, my, VW, VH, false, None);
    assert!(i.tap_meow());
}

#[test]
fn pause_clockout_and_struggle_taps() {
    let mut i = Input::default();
    let (px, py, pw, ph) = pause_rect(VW, VH);
    i.touch.down(1, px + pw / 2.0, py + ph / 2.0, VW, VH, false, None);
    assert!(i.touch.tap[T_PAUSE] && i.tap_pause());
    i.end_frame();
    i.touch.down(2, 640.0, 30.0, VW, VH, false, Some((600.0, 20.0, 80.0, 24.0)));
    assert!(i.touch.tap[T_CLOCKOUT] && i.tap_clockout());
    i.end_frame();
    // during a struggle, a tap anywhere counts as Pounce
    i.touch.down(3, 300.0, 300.0, VW, VH, true, None);
    assert!(i.tap_pounce());
    assert!(i.touch.stick.is_none());
}

#[test]
fn blur_releases_everything() {
    let mut i = Input::default();
    i.touch.down(1, 200.0, 500.0, VW, VH, false, None);
    i.touch.moved(1, 260.0, 500.0);
    let (sx, sy) = centre(T_SPRINT);
    i.touch.down(2, sx, sy, VW, VH, false, None);
    i.blur();
    assert!(!i.act_sprint());
    assert_eq!(i.axis(), (0.0, 0.0, 0.0));
}
