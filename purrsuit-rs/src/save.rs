//! Save data, kept byte-compatible with the HTML build.
//!
//! Web build: localStorage key `purrsuit-save-v1` holds JSON.stringify(save); the "save code"
//! is `PURR1:` + base64(UTF-8 JSON). The same JSON shape, key order and code format are used
//! here so a code copied from either version loads in the other.

use base64::engine::{general_purpose::GeneralPurpose, DecodePaddingMode, GeneralPurposeConfig};
use base64::Engine;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

pub const SAVE_KEY: &str = "purrsuit-save-v1";
pub const CODE_PREFIX: &str = "PURR1:";

fn de_int<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(match v {
        Value::Number(n) => n.as_i64().unwrap_or_else(|| n.as_f64().map(|f| f.round() as i64).unwrap_or(0)),
        Value::String(s) => s.parse::<f64>().map(|f| f.round() as i64).unwrap_or(0),
        Value::Bool(b) => b as i64,
        _ => 0,
    })
}
fn de_ints<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<i64>, D::Error> {
    let v = Value::deserialize(d)?;
    Ok(match v {
        Value::Array(a) => a.iter().map(|x| x.as_f64().map(|f| f.round() as i64).unwrap_or(0)).collect(),
        _ => vec![0; 5],
    })
}
fn de_bool<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    let v = Value::deserialize(d)?;
    // JS uses truthiness for these flags
    Ok(match v {
        Value::Bool(b) => b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        Value::Null => false,
        _ => true,
    })
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Upgrades {
    #[serde(default, deserialize_with = "de_int")]
    pub speed: i64,
    #[serde(default, deserialize_with = "de_int")]
    pub lungs: i64,
    #[serde(default, deserialize_with = "de_int")]
    pub spring: i64,
    #[serde(default, deserialize_with = "de_int")]
    pub meow: i64,
    #[serde(default, deserialize_with = "de_int")]
    pub eyes: i64,
    #[serde(default, deserialize_with = "de_int")]
    pub luck: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn d_unlocked() -> i64 {
    1
}
fn d_five() -> Vec<i64> {
    vec![0; 5]
}
fn d_true() -> bool {
    true
}
fn d_look() -> String {
    "tabby".into()
}
fn d_upg() -> Upgrades {
    Upgrades { speed: 0, lungs: 0, spring: 0, meow: 0, eyes: 0, luck: 0, extra: Map::new() }
}

/// Field order matches defaultSave() in 06_game.js, so JSON.stringify output is reproduced exactly.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Save {
    #[serde(default = "d_unlocked", deserialize_with = "de_int")]
    pub unlocked: i64,
    #[serde(default = "d_five", deserialize_with = "de_ints")]
    pub stars: Vec<i64>,
    #[serde(default = "d_five", deserialize_with = "de_ints")]
    pub best: Vec<i64>,
    #[serde(default, deserialize_with = "de_int")]
    pub fish: i64,
    #[serde(default = "d_upg")]
    pub upg: Upgrades,
    #[serde(rename = "patrolBest", default, deserialize_with = "de_int")]
    pub patrol_best: i64,
    #[serde(default = "d_true", deserialize_with = "de_bool")]
    pub sound: bool,
    #[serde(default = "d_true", deserialize_with = "de_bool")]
    pub music: bool,
    #[serde(default = "d_true", deserialize_with = "de_bool")]
    pub shake: bool,
    #[serde(rename = "seenCrimes", default)]
    pub seen_crimes: Map<String, Value>,
    #[serde(default = "d_look")]
    pub look: String,
    /// keys a newer or older build wrote that this one doesn't know; kept and written back
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for Save {
    fn default() -> Self {
        Save {
            unlocked: 1,
            stars: vec![0; 5],
            best: vec![0; 5],
            fish: 0,
            upg: d_upg(),
            patrol_best: 0,
            sound: true,
            music: true,
            shake: true,
            seen_crimes: Map::new(),
            look: "tabby".into(),
            // Same keys, in the same order, as defaultSave() in the web build.
            extra: {
                let mut m = Map::new();
                m.insert("badges".into(), Value::Object(Map::new()));
                let mut owned = Map::new();
                owned.insert("tabby".into(), Value::Bool(true));
                m.insert("owned".into(), Value::Object(owned));
                m.insert("fishTotal".into(), Value::from(0));
                m
            },
        }
    }
}

impl Save {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
    /// Like the JS loader: defaults first, then the stored object on top.
    pub fn from_json(s: &str) -> Option<Save> {
        let v: Value = serde_json::from_str(s).ok()?;
        if !v.is_object() {
            return None;
        }
        let mut sv: Save = serde_json::from_value(v).ok()?;
        while sv.stars.len() < 5 {
            sv.stars.push(0);
        }
        while sv.best.len() < 5 {
            sv.best.push(0);
        }
        Some(sv)
    }
    pub fn upg(&self, id: &str) -> i64 {
        match id {
            "speed" => self.upg.speed,
            "lungs" => self.upg.lungs,
            "spring" => self.upg.spring,
            "meow" => self.upg.meow,
            "eyes" => self.upg.eyes,
            "luck" => self.upg.luck,
            _ => 0,
        }
    }
}

fn b64() -> GeneralPurpose {
    GeneralPurpose::new(&base64::alphabet::STANDARD, GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent))
}

/// encodeSave(): 'PURR1:' + btoa(unescape(encodeURIComponent(JSON.stringify(save))))
pub fn encode_save(s: &Save) -> String {
    format!("{}{}", CODE_PREFIX, b64().encode(s.to_json().as_bytes()))
}

/// decodeSave(): accepts only PURR1 codes whose JSON is an object with a `stars` array.
pub fn decode_save(code: &str) -> Option<Save> {
    let code = code.trim();
    let body = code.strip_prefix(CODE_PREFIX)?;
    let body: String = body.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    let bytes = b64().decode(body).ok()?;
    let json = String::from_utf8(bytes).ok()?;
    let v: Value = serde_json::from_str(&json).ok()?;
    if !v.get("stars").map(|s| s.is_array()).unwrap_or(false) {
        return None;
    }
    Save::from_json(&json)
}

pub fn save_path() -> std::path::PathBuf {
    let base = sdl2::filesystem::pref_path("Purrsuit", "WhiskerBeat").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("."));
    base.join(format!("{}.json", SAVE_KEY))
}
pub fn load() -> Save {
    std::fs::read_to_string(save_path()).ok().and_then(|s| Save::from_json(&s)).unwrap_or_default()
}
pub fn persist(s: &Save) {
    let p = save_path();
    let tmp = p.with_extension("json.tmp");
    if std::fs::write(&tmp, s.to_json()).is_ok() {
        let _ = std::fs::rename(&tmp, &p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Codes produced by the HTML build's encodeSave() under Node (see tools/js_reference.mjs).
    const JS_DEFAULT: &str = include_str!("../tests/js_default_code.txt");
    const JS_PROGRESS: &str = include_str!("../tests/js_progress_code.txt");

    #[test]
    fn default_save_encodes_like_js() {
        assert_eq!(encode_save(&Save::default()), JS_DEFAULT.trim());
    }
    #[test]
    fn progress_code_round_trips_byte_for_byte() {
        let s = decode_save(JS_PROGRESS).expect("decodes");
        assert_eq!(s.unlocked, 3);
        assert_eq!(s.upg.speed, 2);
        assert_eq!(s.look, "ginger");
        assert_eq!(encode_save(&s), JS_PROGRESS.trim());
    }
    #[test]
    fn rejects_bad_codes() {
        assert!(decode_save("hello").is_none());
        assert!(decode_save("PURR1:!!!").is_none());
        assert!(decode_save(&format!("PURR1:{}", b64().encode("{\"a\":1}"))).is_none());
    }
}
