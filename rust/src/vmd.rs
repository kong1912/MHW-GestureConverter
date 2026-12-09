//! MMD motion (.vmd): bone keys (with interpolation curves), morph keys, IK on/off keys
use crate::bytes::Rd;
use crate::math::{Q, V3};
use crate::sjis;

#[derive(Clone)]
pub struct BoneKey { pub frame: u32, pub pos: V3, pub rot: Q, pub interp: [u8; 64] }
#[derive(Clone)]
pub struct MorphKey { pub frame: u32, pub weight: f64 }
#[derive(Clone)]
pub struct Vmd {
    pub model: String,
    pub bones: std::collections::BTreeMap<String, Vec<BoneKey>>,
    pub morphs: std::collections::BTreeMap<String, Vec<MorphKey>>,
    pub ik: Vec<(u32, Vec<(String, bool)>)>,
    pub last_frame: u32,
}

pub fn read(d: &[u8]) -> Result<Vmd, String> {
    let mut r = Rd::new(d);
    let sig = r.bytes(30)?;
    if !sig.starts_with(b"Vocaloid Motion Data") { return Err("not an MMD motion (.vmd) file".into()); }
    let name_len = if sig.starts_with(b"Vocaloid Motion Data 0002") { 20 } else { 10 };
    let model = sjis::decode(r.bytes(name_len)?);
    let mut bones: std::collections::BTreeMap<String, Vec<BoneKey>> = Default::default();
    let mut last = 0;
    let n = r.u32()?;
    for _ in 0..n {
        let name = sjis::decode(r.bytes(15)?);
        let frame = r.u32()?;
        let pos = r.v3()?;
        let (x, y, z, w) = (r.f32()? as f64, r.f32()? as f64, r.f32()? as f64, r.f32()? as f64);
        let mut interp = [0u8; 64]; interp.copy_from_slice(r.bytes(64)?);
        last = last.max(frame);
        bones.entry(name).or_default().push(BoneKey { frame, pos, rot: Q::new(x, y, z, w).normalize(), interp });
    }
    let mut morphs: std::collections::BTreeMap<String, Vec<MorphKey>> = Default::default();
    let mut ik = vec![];
    if let Ok(n) = r.u32() {
        for _ in 0..n {
            let name = sjis::decode(r.bytes(15)?); let frame = r.u32()?; let weight = r.f32()? as f64;
            last = last.max(frame);
            morphs.entry(name).or_default().push(MorphKey { frame, weight });
        }
        // camera, light, self shadow: skip; then IK / show keys
        let skip = |r: &mut Rd, size: usize| -> Result<(), String> { let n = r.u32()? as usize; r.skip(n * size) };
        if skip(&mut r, 61).is_ok() && skip(&mut r, 28).is_ok() && skip(&mut r, 9).is_ok() {
            if let Ok(n) = r.u32() {
                for _ in 0..n {
                    let frame = r.u32()?; let _show = r.u8()?; let c = r.u32()?;
                    let mut v = vec![];
                    for _ in 0..c { let nm = sjis::decode(r.bytes(20)?); let on = r.u8()? != 0; v.push((nm, on)); }
                    ik.push((frame, v));
                }
            }
        }
    }
    for v in bones.values_mut() { v.sort_by_key(|k| k.frame); v.dedup_by_key(|k| k.frame); }
    for v in morphs.values_mut() { v.sort_by_key(|k| k.frame); v.dedup_by_key(|k| k.frame); }
    ik.sort_by_key(|k| k.0);
    Ok(Vmd { model, bones, morphs, ik, last_frame: last })
}

/// MMD bezier: control points (x1,y1) (x2,y2) in 0..127, returns y for x in 0..1
pub fn bezier(x1: u8, y1: u8, x2: u8, y2: u8, x: f64) -> f64 {
    let (x1, y1, x2, y2) = (x1 as f64 / 127.0, y1 as f64 / 127.0, x2 as f64 / 127.0, y2 as f64 / 127.0);
    if x1 == y1 && x2 == y2 { return x; }
    let f = |t: f64, a: f64, b: f64| { let s = 1.0 - t; 3.0 * s * s * t * a + 3.0 * s * t * t * b + t * t * t };
    let (mut lo, mut hi) = (0.0, 1.0); let mut t = x;
    for _ in 0..40 { t = (lo + hi) / 2.0; if f(t, x1, x2) < x { lo = t; } else { hi = t; } }
    f(t, y1, y2)
}

impl BoneKey {
    /// curve for channel c (0 x, 1 y, 2 z, 3 rotation) of the segment that ENDS at this key
    pub fn curve(&self, c: usize, x: f64) -> f64 { let i = &self.interp; bezier(i[c], i[4 + c], i[8 + c], i[12 + c], x) }
}

/// bone (position, rotation) at frame f (fractional) from its keys
pub fn sample_bone(keys: &[BoneKey], f: f64) -> (V3, Q) {
    if keys.is_empty() { return ([0.0; 3], crate::math::QI); }
    if f <= keys[0].frame as f64 { return (keys[0].pos, keys[0].rot); }
    let i = keys.partition_point(|k| (k.frame as f64) <= f);
    if i >= keys.len() { let k = keys.last().unwrap(); return (k.pos, k.rot); }
    let (a, b) = (&keys[i - 1], &keys[i]);
    let x = (f - a.frame as f64) / (b.frame - a.frame) as f64;
    let mut p = [0.0; 3];
    for c in 0..3 { let t = b.curve(c, x); p[c] = a.pos[c] + (b.pos[c] - a.pos[c]) * t; }
    (p, a.rot.slerp(b.rot, b.curve(3, x)))
}

pub fn sample_morph(keys: &[MorphKey], f: f64) -> f64 {
    if keys.is_empty() { return 0.0; }
    if f <= keys[0].frame as f64 { return keys[0].weight; }
    let i = keys.partition_point(|k| (k.frame as f64) <= f);
    if i >= keys.len() { return keys.last().unwrap().weight; }
    let (a, b) = (&keys[i - 1], &keys[i]);
    a.weight + (b.weight - a.weight) * (f - a.frame as f64) / (b.frame - a.frame) as f64
}

/// MMD pose (.vpd, text): one key at frame 0 per bone
pub fn read_vpd(d: &[u8]) -> Result<Vmd, String> {
    let lines: Vec<String> = d.split(|&c| c == b'\n').map(|l| sjis::decode(l).trim().to_string()).collect();
    if !lines.first().map(|l| l.starts_with("Vocaloid Pose Data")).unwrap_or(false) { return Err("not an MMD pose (.vpd) file".into()); }
    let strip = |l: &str| -> String { l.split("//").next().unwrap_or("").trim().trim_end_matches(';').to_string() };
    let nums = |l: &str| -> Vec<f64> { strip(l).split(',').filter_map(|x| x.trim().parse().ok()).collect() };
    let mut bones: std::collections::BTreeMap<String, Vec<BoneKey>> = Default::default();
    let mut model = String::new();
    let mut i = 0;
    while i < lines.len() {
        let l = &lines[i];
        if model.is_empty() && i > 0 && strip(l).ends_with(".osm") { model = strip(l).trim_end_matches(".osm").to_string(); }
        if l.starts_with("Bone") && l.contains('{') && i + 2 < lines.len() {
            let name = l.splitn(2, '{').nth(1).unwrap_or("").trim().to_string();
            let (p, q) = (nums(&lines[i + 1]), nums(&lines[i + 2]));
            if p.len() == 3 && q.len() == 4 {
                let mut interp = [20u8; 64]; for c in 0..4 { interp[8 + c] = 107; interp[12 + c] = 107; }
                bones.entry(name).or_default().push(BoneKey { frame: 0, pos: [p[0], p[1], p[2]], rot: Q::new(q[0], q[1], q[2], q[3]).normalize(), interp });
            }
            i += 3; continue;
        }
        i += 1;
    }
    if bones.is_empty() { return Err("no bones in this pose file".into()); }
    Ok(Vmd { model, bones, morphs: Default::default(), ik: vec![], last_frame: 0 })
}
