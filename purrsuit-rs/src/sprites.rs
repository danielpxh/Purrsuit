//! Pre-drawn sprite cache.
//!
//! People, cars, trees, lamps and traffic lights are vector art: dozens of filled and
//! stroked paths each. Drawing them from scratch every frame is most of the world
//! overlay's cost, which matters on phones. Instead each distinct pose is drawn once into
//! a small image at the resolution the current screen needs, and later frames only copy
//! that image. The art routines themselves are unchanged; the cache calls them.
//!
//! A pose is identified by a key built from everything that changes the picture (view,
//! walk-cycle step, held item, expression and so on). Continuous values such as the walk
//! phase are rounded to a few steps, so a walking person settles into a loop of a dozen
//! images. Images not used for a while are dropped once the cache passes its memory budget.

use crate::canvas::Canvas;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use tiny_skia::Pixmap;

/// Rough upper bound on cached pixels before old images are dropped (bytes).
const BUDGET: usize = 32 << 20;

struct Entry {
    pix: Pixmap,
    /// sprite box in world units, relative to the anchor
    x0: f64,
    y0: f64,
    used: u64,
}

pub struct SpriteCache {
    scale: f64,
    map: HashMap<u64, Entry>,
    bytes: usize,
    frame: u64,
    pub enabled: bool,
    pub hits: u64,
    pub misses: u64,
}

impl Default for SpriteCache {
    fn default() -> Self {
        SpriteCache { scale: 1.0, map: HashMap::new(), bytes: 0, frame: 0, enabled: true, hits: 0, misses: 0 }
    }
}

/// Hash any tuple of key parts into one cache key.
pub fn key<T: Hash>(parts: T) -> u64 {
    let mut h = DefaultHasher::new();
    parts.hash(&mut h);
    h.finish()
}

impl SpriteCache {
    /// Raster scale for this frame (device pixels per world unit, rounded up to a quarter so
    /// small camera zooms reuse the same images). A new scale empties the cache.
    pub fn begin_frame(&mut self, scale: f64) {
        let s = ((scale * 4.0).ceil() / 4.0).clamp(0.5, 4.0);
        if (s - self.scale).abs() > 1e-9 {
            self.clear();
            self.scale = s;
        }
        self.frame += 1;
        if self.bytes > BUDGET {
            self.evict();
        }
    }
    pub fn clear(&mut self) {
        self.map.clear();
        self.bytes = 0;
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn scale(&self) -> f64 {
        self.scale
    }
    /// Drop the least recently used half.
    fn evict(&mut self) {
        let mut ages: Vec<u64> = self.map.values().map(|e| e.used).collect();
        ages.sort_unstable();
        let cut = ages[ages.len() / 2];
        self.map.retain(|_, e| e.used > cut);
        self.bytes = self.map.values().map(|e| e.pix.data().len()).sum();
    }

    /// Draw the sprite `k` with its anchor at (ax, ay) in the canvas's current transform.
    /// `bx` is the sprite's box (x0, y0, w, h) in world units around the anchor, and `draw`
    /// paints the sprite with its anchor at the origin. On a miss `draw` runs once into a
    /// new image; with the cache disabled it paints straight onto `g` as before.
    pub fn blit(&mut self, g: &mut Canvas, k: u64, bx: (f64, f64, f64, f64), ax: f64, ay: f64, draw: impl FnOnce(&mut Canvas)) {
        if !self.enabled {
            g.save();
            g.translate(ax, ay);
            draw(g);
            g.restore();
            return;
        }
        let frame = self.frame;
        if let Some(e) = self.map.get_mut(&k) {
            e.used = frame;
            self.hits += 1;
            let s = self.scale;
            g.draw_image(&e.pix, ax + e.x0, ay + e.y0, e.pix.width() as f64 / s, e.pix.height() as f64 / s);
            return;
        }
        self.misses += 1;
        let s = self.scale;
        // snap the box to whole device pixels so the image maps back exactly
        let px0 = (bx.0 * s).floor();
        let py0 = (bx.1 * s).floor();
        let pw = ((bx.0 + bx.2) * s).ceil() - px0;
        let ph = ((bx.1 + bx.3) * s).ceil() - py0;
        let mut c = Canvas::new(pw.max(1.0) as u32, ph.max(1.0) as u32, g.fonts.clone());
        c.set_transform(s, 0.0, 0.0, s, -px0, -py0);
        draw(&mut c);
        let e = Entry { pix: c.pix, x0: px0 / s, y0: py0 / s, used: frame };
        g.draw_image(&e.pix, ax + e.x0, ay + e.y0, e.pix.width() as f64 / s, e.pix.height() as f64 / s);
        self.bytes += e.pix.data().len();
        self.map.insert(k, e);
    }
}

