//! Renders every kind of shop front side by side to a PNG (art check without a window).
use purrsuit::art::draw_building;
use purrsuit::canvas::{Canvas, Fonts};
use purrsuit::world::{Building, SHOP_NAMES};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "shops.png".into());
    let mut names: Vec<&str> = SHOP_NAMES.to_vec();
    names.push("FISH");
    let (cols, bw, bh) = (6, 3, 4);
    let rows = (names.len() + cols - 1) / cols;
    let mut c = Canvas::new((cols as i32 * (bw + 1) * 48) as u32, (rows as i32 * (bh + 1) * 48) as u32, Fonts::load());
    c.clear_color("#e8dcc6");
    for (i, name) in names.iter().enumerate() {
        let (col, row) = ((i % cols) as i32, (i / cols) as i32);
        let (x, y) = (col * (bw + 1), row * (bh + 1));
        let w = if i % 3 == 2 { 2 } else { bw };
        let b = Building {
            x,
            y,
            w,
            h: bh,
            color: "#e8836b",
            roof: "#8a4f4a",
            kind: if *name == "FISH" { "fish" } else { "shop" },
            seed: 1000 + i as u32,
            alarm: 0.0,
            door: (x + w / 2, y + bh),
            sign: Some(name.to_string()),
        };
        draw_building(&mut c, &b);
    }
    c.pix.save_png(&out).unwrap();
}
