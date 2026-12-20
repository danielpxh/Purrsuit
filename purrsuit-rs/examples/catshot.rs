//! Renders Officer Whiskers in each coat to a PNG sheet (art check without a window).
use purrsuit::art::{cat_look, draw_cat};
use purrsuit::canvas::{Canvas, Fonts};
use purrsuit::entities::Cat;
use purrsuit::util::Face;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "cats.png".into());
    let mut c = Canvas::new(1000, 300, Fonts::load());
    c.clear_color("#ffd23f");
    for (i, (look, face)) in [("tabby", Face::Down), ("ginger", Face::Right), ("silver", Face::Up), ("smoke", Face::Left)].iter().enumerate() {
        let mut cat = Cat::new(0.0, 0.0);
        cat.face = *face;
        cat.seed = 1.0;
        c.save();
        c.translate(125.0 + i as f64 * 250.0, 260.0);
        c.scale(4.0, 4.0);
        draw_cat(&mut c, &cat, &cat_look(look), 0.3);
        c.restore();
    }
    c.pix.save_png(&out).unwrap();
}
