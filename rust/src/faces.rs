//! MMD face keys -> game face expressions (vanilla pl_face ids) on the gesture's face channel (bone 251).
//! Port of our scripts vmd_face_choreo.py + dance_face_ids.py (Happy Halloween faces, Kong 2026-10-23 "happy with it"):
//!   wink -> 116 | はぅ / 笑い: mouth open -> 450, closed -> 440 | blink -> 69 | にやり -> 430
//!   singing: う/お -> 503, あ/い/え -> 61 (410 when あ is wide open) | にこり -> 60 | else 125 neutral
//! Runs shorter than 0.2 s (blinks 0.1 s) merge into the NEXT expression. Bone 251: X = face id, Y = 30 for 6 frames at a switch, then 10.01.
use crate::math::V3;
use crate::vmd::{sample_morph, Vmd};

pub fn face_at(v: &Vmd, f: f64) -> u32 {
    let g = |n: &str| v.morphs.get(n).map(|k| sample_morph(k, f)).unwrap_or(0.0);
    let mut shp = 'あ'; let mut op = -1.0;
    for c in ['あ', 'い', 'う', 'え', 'お'] { let w = g(&c.to_string()); if w > op { op = w; shp = c; } }
    if g("ウィンク") > 0.5 { return 116; }
    if g("はぅ") > 0.5 || g("笑い") > 0.5 { return if op > 0.3 { 450 } else { 440 }; }
    if g("まばたき") > 0.6 { return 69; }
    if g("にやり") > 0.5 { return 430; }
    if op > 0.3 { return if shp == 'う' || shp == 'お' { 503 } else if shp == 'あ' && op > 0.85 { 410 } else { 61 }; }
    if g("にこり") > 0.3 { return 60; }
    125
}

/// expression runs over MMD frames first..=last -> (game frame relative to `first`, face id)
pub fn choreo(v: &Vmd, first: u32, last: u32) -> Vec<(u32, u32)> {
    if v.morphs.is_empty() { return vec![]; }
    let mut runs: Vec<(u32, u32)> = vec![];
    for f in first..=last { let id = face_at(v, f as f64); if runs.last().map(|r| r.1) != Some(id) { runs.push((f, id)); } }
    let dur = |r: &Vec<(u32, u32)>, i: usize| ((if i + 1 < r.len() { r[i + 1].0 } else { last + 1 }) - r[i].0) as f64 / 30.0;
    loop {
        let mut changed = false;
        for i in 1..runs.len().saturating_sub(1) {
            let lim = if runs[i].1 == 69 { 0.10 } else { 0.20 };
            if dur(&runs, i) < lim { runs[i + 1].0 = runs[i].0; runs.remove(i); changed = true; break; }
        }
        for i in 1..runs.len() { if runs[i].1 == runs[i - 1].1 { runs.remove(i); changed = true; break; } }
        if !changed { break; }
    }
    runs.iter().map(|(f, id)| (2 * (f - first), *id)).collect()
}

/// bone-251 keys from switches (game frames), as dance_face_ids.py
pub fn keys(ev: &[(u32, u32)], frames: u32) -> Vec<(u32, V3)> {
    let mut k = vec![];
    for (i, &(f, id)) in ev.iter().enumerate() {
        let nf = if i + 1 < ev.len() { ev[i + 1].0 } else { frames };
        if nf <= f { continue; }
        k.push((f, [id as f64, 30.0, 0.0]));
        if nf - f > 6 { k.push((f + 6, [id as f64, 10.01, 0.0])); }
    }
    if k.is_empty() { k.push((0, [125.0, 10.01, 0.0])); }
    k
}
