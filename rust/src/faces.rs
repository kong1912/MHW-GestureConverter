//! MMD face keys -> game face expressions (vanilla pl_face ids) on the gesture's face channel (bone 251).
//! Port of our scripts vmd_face_choreo.py + dance_face_ids.py (Happy Halloween faces, Kong 2026-10-23 "happy with it"):
//!   wink -> 116 | はぅ / 笑い: mouth open -> 450, closed -> 440 | blink -> 69 | にやり -> 430
//!   singing: う/お -> 503, あ/い/え -> 61 (410 when あ is wide open) | にこり -> 60 | else 125 neutral
//! Runs shorter than 0.2 s (blinks 0.1 s) merge into the NEXT expression. Bone 251: X = face id, Y = 30 for 6 frames at a switch, then 10.01.
use crate::math::V3;
use crate::vmd::{sample_morph, Vmd};

/// which game face each kind of MMD face becomes (editable in the app)
pub const RULES: [(&str, u32); 10] = [
    ("Wink (ウィンク)", 116), ("Laugh, mouth open (はぅ / 笑い)", 450), ("Laugh, mouth closed (はぅ / 笑い)", 440), ("Blink (まばたき)", 69),
    ("Smirk (にやり)", 430), ("Singing o / u (う お)", 503), ("Singing a / i / e (あ い え)", 61), ("Singing, wide open (あ)", 410),
    ("Smile (にこり)", 60), ("Anything else (neutral)", 125),
];
pub fn default_map() -> [u32; 10] { RULES.map(|x| x.1) }

/// names of the game faces we know (face id = entry in pl_face.lmt); the rest are numbered
pub const FACE_NAMES: &[(u32, &str)] = &[
    (60, "Smile"), (61, "Singing (open mouth)"), (69, "Eyes closed"), (116, "Wink"), (125, "Neutral"),
    (400, "Guild card 1"), (401, "Guild card 2"), (402, "Guild card 3"),
    (410, "Singing (wide open)"), (430, "Smirk"), (440, "Laugh (mouth closed)"), (450, "Laugh (mouth open)"), (503, "Singing (o / u)"),
];

pub fn face_at(v: &Vmd, f: f64) -> u32 { face_at_map(v, f, &default_map()) }
pub fn face_at_map(v: &Vmd, f: f64, m: &[u32; 10]) -> u32 {
    let g = |n: &str| v.morphs.get(n).map(|k| sample_morph(k, f)).unwrap_or(0.0);
    let mut shp = 'あ'; let mut op = -1.0;
    for c in ['あ', 'い', 'う', 'え', 'お'] { let w = g(&c.to_string()); if w > op { op = w; shp = c; } }
    if g("ウィンク") > 0.5 { return m[0]; }
    if g("はぅ") > 0.5 || g("笑い") > 0.5 { return if op > 0.3 { m[1] } else { m[2] }; }
    if g("まばたき") > 0.6 { return m[3]; }
    if g("にやり") > 0.5 { return m[4]; }
    if op > 0.3 { return if shp == 'う' || shp == 'お' { m[5] } else if shp == 'あ' && op > 0.85 { m[7] } else { m[6] }; }
    if g("にこり") > 0.3 { return m[8]; }
    m[9]
}

/// expression runs over MMD frames first..=last -> (game frame relative to `first`, face id)
pub fn choreo(v: &Vmd, first: u32, last: u32) -> Vec<(u32, u32)> { choreo_map(v, first, last, &default_map()) }
pub fn choreo_map(v: &Vmd, first: u32, last: u32, m: &[u32; 10]) -> Vec<(u32, u32)> {
    if v.morphs.is_empty() { return vec![]; }
    let mut runs: Vec<(u32, u32)> = vec![];
    for f in first..=last { let id = face_at_map(v, f as f64, m); if runs.last().map(|r| r.1) != Some(id) { runs.push((f, id)); } }
    let dur = |r: &Vec<(u32, u32)>, i: usize| ((if i + 1 < r.len() { r[i + 1].0 } else { last + 1 }) - r[i].0) as f64 / 30.0;
    loop {
        let mut changed = false;
        for i in 1..runs.len().saturating_sub(1) {
            let lim = if runs[i].1 == m[3] { 0.10 } else { 0.20 };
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

/// face switches of a game gesture entry (its bone-251 keys: X = face id)
pub fn from_entry(e: &crate::lmt::Entry) -> Vec<(u32, u32)> {
    let Some(t) = e.tracks.iter().find(|t| t.bone == 251 && t.usage == 1) else { return vec![] };
    let mut ev: Vec<(u32, u32)> = vec![];
    for (f, v) in &t.keys { let id = v[0].round().max(0.0) as u32; if ev.last().map(|x| x.1) != Some(id) { ev.push((*f, id)); } }
    ev
}
/// the face id showing at game frame f
pub fn id_at(ev: &[(u32, u32)], f: f64) -> (u32, f64) {
    let i = ev.partition_point(|x| x.0 as f64 <= f);
    if i == 0 { return (125, f); }
    (ev[i - 1].1, f - ev[i - 1].0 as f64)
}

/// expression bones: id -> (turn, move from the neutral face, scale)
pub type FacePose = std::collections::HashMap<i32, (crate::math::Q, [f32; 3], [f32; 3])>;

/// the game's own face expressions (vanilla pl_face.lmt from the game chunk, built in)
pub struct FaceLib { pub lmt: crate::lmt::Lmt, pub ids: Vec<u32>, neutral: std::collections::HashMap<i32, [f64; 3]> }
impl FaceLib {
    pub fn new() -> FaceLib {
        let lmt = crate::lmt::Lmt::read(include_bytes!("data/pl_face.lmt").to_vec()).expect("built-in face file");
        let ids: Vec<u32> = (0..lmt.offsets.len()).filter(|&i| lmt.offsets[i] != 0).map(|i| i as u32).collect();
        let mut neutral = std::collections::HashMap::new();
        if let Ok(Some(e)) = lmt.entry(125) { for t in &e.tracks { if t.usage == 1 && t.bone >= 300 { neutral.insert(t.bone, crate::lmt::sample_v(&t.keys, 0.0)); } } }
        FaceLib { lmt, ids, neutral }
    }
    pub fn frames(&self, id: u32) -> u32 { self.lmt.entry(id as usize).ok().flatten().map(|e| e.frames).unwrap_or(1) }
    /// the face `id` at `f` frames after it started (long faces loop or hold their last frame)
    pub fn pose(&self, id: u32, f: f64) -> FacePose {
        let mut out = FacePose::new();
        let Ok(Some(e)) = self.lmt.entry(id as usize) else { return out };
        let fr = e.frames.max(1) as f64;
        let f = if e.loop_frame >= 0 && fr > 1.0 { f % fr } else { f.min(fr - 1.0) };
        for t in &e.tracks {
            if t.bone < 300 || t.keys.is_empty() { continue; }
            let x = out.entry(t.bone).or_insert((crate::math::QI, [0.0; 3], [1.0; 3]));
            match t.usage {
                0 => x.0 = crate::lmt::sample_q(&t.keys, f),
                1 => { let v = crate::lmt::sample_v(&t.keys, f); let n = self.neutral.get(&t.bone).copied().unwrap_or(v); x.1 = [(v[0] - n[0]) as f32, (v[1] - n[1]) as f32, (v[2] - n[2]) as f32]; }
                2 => { let v = crate::lmt::sample_v(&t.keys, f); x.2 = [v[0] as f32, v[1] as f32, v[2] as f32]; }
                _ => {}
            }
        }
        out
    }
}
pub fn face_name(id: u32) -> String { FACE_NAMES.iter().find(|x| x.0 == id).map(|x| x.1.to_string()).unwrap_or_default() }
