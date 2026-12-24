//! Reads the EQ files MAONO Link imports and exports, so presets from Maono's website work here, and
//! writes the `.cfg` kind.
//! The format comes from the files Maono offers for download:
//!
//! - `.cfg` (PD200W, faq.maono.com/docs/PD200W-microphone-eq): JSON whose `curve_contains` holds the
//!   curve as JSON text: `HPF`, `LPF` and five `map_points`, each one JSON text again.
//! - `.equ` (PD300X, maono.com download center): only the curve, with ten `map_points`, XORed with
//!   a fixed key and then Base64.
//!
//! Filter types: 0 peak, 1 low shelf and 2 high shelf, as the PD300X files use them (type 1 at
//! 26 Hz, type 2 from 11 kHz up). HPF and LPF go by their place, not by their type: some of Maono's
//! files give 4 and 3 there, others 0.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::model::{EqBand, FilterType, HPF_INDEX};

const EQU_KEY: &[u8] = b"Leventure233";

/// The point of a parametric band the file does not use.
const UNUSED: EqBand = EqBand { enabled: false, filter: FilterType::Peaking, frequency: 1000, gain_db: 0.0, q: 1.0 };

#[derive(Debug, Clone, PartialEq)]
pub struct MaonoPreset {
    /// The name in the file; empty when it has none.
    pub name: String,
    /// Always [`crate::model::EQ_BANDS`] entries.
    pub eq: Vec<EqBand>,
}

/// A `.cfg` file, or the curve itself (`.equ`).
#[derive(Deserialize)]
#[serde(untagged)]
enum File {
    Config {
        #[serde(rename = "InfoName", default)]
        name: String,
        curve_contains: String,
    },
    Curve(Curve),
}

#[derive(Serialize, Deserialize)]
struct Curve {
    #[serde(rename = "HPF")]
    hpf: String,
    #[serde(rename = "LPF")]
    lpf: String,
    map_points: Vec<String>,
    #[serde(default)]
    curve_name: String,
    #[serde(rename = "blnBypass", default)]
    bypass: bool,
}

#[derive(Serialize, Deserialize)]
struct Point {
    #[serde(rename = "Gain")]
    gain: f32,
    #[serde(rename = "Q")]
    q: f32,
    #[serde(rename = "blnBypass")]
    bypass: bool,
    #[serde(rename = "frequence")]
    frequency: f32,
    #[serde(rename = "type")]
    kind: u8,
}

/// The preset in the text of a `.cfg` or `.equ` file.
pub fn parse(text: &str) -> Result<MaonoPreset> {
    let text = text.trim_start_matches('\u{feff}').trim();
    let (name, curve) = match if text.starts_with('{') { json(text)? } else { json(&decode_equ(text)?)? } {
        File::Config { name, curve_contains } => (name, json::<Curve>(&curve_contains)?),
        File::Curve(curve) => (String::new(), curve),
    };
    let points = curve.map_points.iter().map(|p| json(p).and_then(parametric)).collect::<Result<Vec<_>>>()?;
    let mut eq = fit(points)?;
    eq.push(pass(json(&curve.hpf)?, FilterType::HighPass));
    eq.push(pass(json(&curve.lpf)?, FilterType::LowPass));
    if curve.bypass {
        eq.iter_mut().for_each(|b| b.enabled = false);
    }
    let name = if name.trim().is_empty() { curve.curve_name } else { name };
    Ok(MaonoPreset { name: name.trim().to_string(), eq })
}

/// `eq` (7 bands) as the text of a `.cfg` file, which [`parse`] and MAONO Link read.
pub fn to_cfg(name: &str, eq: &[EqBand]) -> String {
    let points: Vec<String> = eq.iter().map(|b| text(&point(b))).collect();
    let (map_points, passes) = points.split_at(HPF_INDEX);
    let curve = Curve {
        hpf: passes[0].clone(),
        lpf: passes[1].clone(),
        map_points: map_points.to_vec(),
        curve_name: name.to_string(),
        bypass: false,
    };
    serde_json::json!({ "InfoName": name, "curve_contains": text(&curve), "device_name": "PD200X" }).to_string()
}

fn text(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("numbers and text are always JSON")
}

fn point(b: &EqBand) -> Point {
    let kind = match b.filter {
        FilterType::Peaking => 0,
        FilterType::LowShelf => 1,
        FilterType::HighShelf => 2,
        FilterType::LowPass => 3,
        FilterType::HighPass => 4,
    };
    Point { gain: b.gain_db, q: b.q, bypass: !b.enabled, frequency: f32::from(b.frequency), kind }
}

fn json<T: DeserializeOwned>(text: &str) -> Result<T> {
    serde_json::from_str(text).map_err(|e| Error::PresetFormat(e.to_string()))
}

fn parametric(p: Point) -> Result<EqBand> {
    let filter = match p.kind {
        0 => FilterType::Peaking,
        1 => FilterType::LowShelf,
        2 => FilterType::HighShelf,
        other => return Err(Error::PresetFormat(format!("filter type {other}"))),
    };
    Ok(band(p, filter))
}

fn pass(p: Point, filter: FilterType) -> EqBand {
    EqBand { gain_db: 0.0, ..band(p, filter) }
}

fn band(p: Point, filter: FilterType) -> EqBand {
    // `as` saturates, `clamped` then keeps what the firmware takes.
    let frequency = p.frequency.round() as u16;
    EqBand { enabled: !p.bypass, filter, frequency, gain_db: p.gain, q: p.q }.clamped()
}

/// The EQ files of the PD300X have ten parametric bands, the PD200X has five. Bands without effect make room; a
/// preset that needs more is refused rather than changed in sound.
fn fit(points: Vec<EqBand>) -> Result<Vec<EqBand>> {
    let mut bands = points;
    if bands.len() > HPF_INDEX {
        bands.retain(|b| b.enabled && b.gain_db != 0.0);
    }
    if bands.len() > HPF_INDEX {
        return Err(Error::PresetTooManyBands(bands.len()));
    }
    bands.resize(HPF_INDEX, UNUSED);
    Ok(bands)
}

fn decode_equ(text: &str) -> Result<String> {
    let bytes = base64(text).ok_or_else(|| Error::PresetFormat("neither JSON nor Base64".into()))?;
    let plain = bytes.iter().zip(EQU_KEY.iter().cycle()).map(|(b, k)| b ^ k).collect();
    String::from_utf8(plain).map_err(|e| Error::PresetFormat(e.to_string()))
}

/// Standard Base64; too little to be worth a dependency.
fn base64(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let digits = text
        .trim_end_matches('=')
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .map(|b| ALPHABET.iter().position(|&a| a == b).map(|i| i as u32))
        .collect::<Option<Vec<_>>>()?;
    Some(
        digits
            .chunks(4)
            .flat_map(|c| {
                let bits = c.iter().enumerate().fold(0, |acc, (i, d)| acc | d << (18 - 6 * i));
                bits.to_be_bytes().into_iter().skip(1).take(c.len() * 6 / 8)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::EQ_BANDS;
    use serde_json::json;

    fn point(kind: u8, frequency: f64, gain: f64, q: f64, bypass: bool) -> String {
        json!({ "Gain": gain, "Q": q, "blnBypass": bypass, "frequence": frequency, "type": kind }).to_string()
    }

    fn curve(points: &[String]) -> serde_json::Value {
        json!({
            "HPF": point(4, 56.234, -1.0, 1.0, false),
            "LPF": point(3, 10919.745, -1.0, 1.0, true),
            "blnBypass": false,
            "curve_name": "Curve",
            "map_points": points,
            "sample_rate": 48000
        })
    }

    fn cfg(name: &str, curve: &serde_json::Value) -> String {
        json!({ "InfoName": name, "curve_contains": curve.to_string(), "device_name": "PD200XW" }).to_string()
    }

    fn five() -> Vec<String> {
        vec![
            point(0, 120.0, 5.0, 1.0, false),
            point(1, 350.4, -2.04, 1.2, false),
            point(2, 1500.0, 30.0, 1.0, false),
            point(0, 4000.0, 0.0, 1.2, false),
            point(0, 8000.0, -3.0, 1.0, true),
        ]
    }

    #[test]
    fn reads_a_cfg() {
        let p = parse(&format!("\u{feff}{}\n", cfg("Podcast", &curve(&five())))).unwrap();
        let b = |enabled, filter, frequency, gain_db, q| EqBand { enabled, filter, frequency, gain_db, q };
        assert_eq!(p.name, "Podcast");
        assert_eq!(
            p.eq,
            [
                b(true, FilterType::Peaking, 120, 5.0, 1.0),
                b(true, FilterType::LowShelf, 350, -2.0, 1.2),
                b(true, FilterType::HighShelf, 1500, 12.0, 1.0),
                b(true, FilterType::Peaking, 4000, 0.0, 1.2),
                b(false, FilterType::Peaking, 8000, -3.0, 1.0),
                b(true, FilterType::HighPass, 56, 0.0, 1.0),
                b(false, FilterType::LowPass, 10920, 0.0, 1.0),
            ]
        );
    }

    #[test]
    fn the_name_falls_back_to_the_curve() {
        assert_eq!(parse(&cfg(" ", &curve(&five()))).unwrap().name, "Curve");
    }

    #[test]
    fn a_bypassed_curve_switches_every_band_off() {
        let mut c = curve(&five());
        c["blnBypass"] = json!(true);
        assert!(parse(&cfg("Off", &c)).unwrap().eq.iter().all(|b| !b.enabled));
    }

    #[test]
    fn ten_bands_fit_when_at_most_five_do_something() {
        let mut points = vec![point(0, 31.0, 0.0, 1.0, false); 4];
        points.push(point(0, 9566.0, -3.5, 5.0, true));
        points.push(point(0, 280.0, -5.0, 1.5, false));
        let p = parse(&curve(&points).to_string()).unwrap();
        assert_eq!(p.eq.len(), EQ_BANDS);
        assert_eq!((p.eq[0].frequency, p.eq[0].gain_db), (280, -5.0));
        assert!(p.eq[1..HPF_INDEX].iter().all(|b| !b.enabled));
        assert_eq!(p.eq[HPF_INDEX].filter, FilterType::HighPass);

        let six = vec![point(0, 280.0, -5.0, 1.5, false); 6];
        assert!(matches!(parse(&curve(&six).to_string()), Err(Error::PresetTooManyBands(6))));
    }

    #[test]
    fn what_is_written_reads_back() {
        let eq = parse(&cfg("Podcast", &curve(&five()))).unwrap().eq;
        for eq in [eq, crate::presets::NATURAL.to_vec()] {
            let text = to_cfg("Mein \"Podcast\" ä", &eq);
            assert_eq!(parse(&text).unwrap(), MaonoPreset { name: "Mein \"Podcast\" ä".into(), eq });
            assert!(!text.contains("00000"), "short numbers: {text}");
        }
    }

    #[test]
    fn reads_an_equ() {
        // {"HPF":"…70 Hz…","LPF":"…off…","curve_name":"Test","map_points":[]}, encoded like Maono's files
        let equ = "N0c+NShWT1JHSW8RCwQfCzJWT1JIAx8TEEcnOUxOVUNJEm8RLgkYJxcEFAEWbhEJbAMXCR0RWVI5EFVBKRQDAAAXEC5HCBMEfElWOUwADAIAbhEJbFULR0JUVz41dBEJbEcNOUwzFBsLbhEJbEhHSU4oVyM5EAkTfUlWOUwWGRwnS0NSPxYqR1RUAQAQVx8TEEcQFwsFABcLUVZvbl9WV1xERUJJEm8ROBwGADJWT1JVTxEfbEcVEBwCEC0LU15Wbl9WRzoRBgZHHhMRIQQGOh4bHBwRQREJbD4rGA==";
        let p = parse(equ).unwrap();
        assert_eq!(p.name, "Test");
        assert_eq!((p.eq[HPF_INDEX].enabled, p.eq[HPF_INDEX].frequency), (true, 70));
    }

    #[test]
    fn other_files_are_refused() {
        let unknown_type = cfg("X", &curve(&[point(7, 100.0, 1.0, 1.0, false)]));
        for text in ["", "{}", "hello world", "aGVsbG8=", "\u{fffd}PNG", r#"{"curve_contains": "{}"}"#, &unknown_type] {
            assert!(matches!(parse(text), Err(Error::PresetFormat(_))), "{text}");
        }
    }
}
