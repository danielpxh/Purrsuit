//! Checks the Rust port against reference data produced by the HTML build's own
//! code (tools/js_reference.mjs runs the JS in node and writes tests/js_*.txt|json).

use purrsuit::audio::{render_offline, SFX_NAMES};
use purrsuit::game::SHIFTS;
use purrsuit::world::World;
use serde_json::Value;

#[test]
fn city_layouts_match_html_build() {
    let refs: Value = serde_json::from_str(include_str!("js_layouts.json")).unwrap();
    for (i, def) in SHIFTS.iter().enumerate() {
        let r = &refs[i.to_string()];
        assert_eq!(r["theme"], def.theme);
        assert_eq!(r["seed"].as_u64().unwrap() as u32, def.seed);
        let w = World::new(def.theme, def.seed);
        assert_eq!(w.w as u64, r["W"].as_u64().unwrap(), "{} width", def.name);
        assert_eq!(w.h as u64, r["H"].as_u64().unwrap(), "{} height", def.name);
        let tiles: Vec<u8> = r["tiles"].as_str().unwrap().split(',').map(|s| s.parse().unwrap()).collect();
        let diff = w.t.iter().zip(&tiles).filter(|(a, b)| a != b).count();
        assert_eq!(diff, 0, "{}: {} tiles differ from the HTML build", def.name, diff);
        let blocks: Vec<&str> = r["blocks"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert_eq!(w.block_types, blocks, "{} block types", def.name);
        let b: Vec<[i64; 4]> = r["buildings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| {
                let a = v.as_array().unwrap();
                [a[0].as_i64().unwrap(), a[1].as_i64().unwrap(), a[2].as_i64().unwrap(), a[3].as_i64().unwrap()]
            })
            .collect();
        let mine: Vec<[i64; 4]> = w.buildings.iter().map(|b| [b.x as i64, b.y as i64, b.w as i64, b.h as i64]).collect();
        assert_eq!(mine, b, "{} buildings", def.name);
        assert_eq!(w.pigeon_spots.len() as u64, r["pigeonSpots"].as_u64().unwrap(), "{} pigeon spots", def.name);
    }
}

#[test]
fn every_sound_effect_makes_sound() {
    for name in SFX_NAMES {
        if name.starts_with("music:") {
            continue;
        }
        let buf = render_offline(name, 1.5);
        let peak = buf.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(buf.iter().all(|s| s.is_finite()), "{name}: NaN in output");
        assert!(peak > 0.005, "{name} is silent (peak {peak})");
        assert!(peak <= 1.0, "{name} clips (peak {peak})");
    }
}

#[test]
fn music_moods_play() {
    for name in SFX_NAMES.iter().filter(|n| n.starts_with("music:")) {
        let buf = render_offline(name, 3.0);
        let peak = buf.iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.005, "{name} is silent");
    }
}
