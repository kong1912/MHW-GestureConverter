//! MHW motion files (.lmt): read every track type, sample them, and add one new entry (appended, other entries untouched)
use crate::bytes::*;
use crate::math::{Q, V3};

#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "dev"), allow(dead_code))] // read by the developer commands
pub struct Track { pub btype: u8, pub usage: u8, pub bone: i32, pub keys: Vec<(u32, [f64; 4])> }
#[derive(Clone, Debug)]
#[cfg_attr(not(feature = "dev"), allow(dead_code))] // read by the developer commands
pub struct Entry { pub frames: u32, pub loop_frame: i32, pub timl: u64, pub tracks: Vec<Track> }
pub struct Lmt { pub data: Vec<u8>, pub offsets: Vec<u64> }

struct Qv { a: Vec<u64>, bpe: u32, eb: u32 }
impl Qv {
    fn new(a: Vec<u64>, bpe: u32) -> Qv { Qv { a, bpe, eb: bpe } }
    fn take(&mut self, n: u32) -> u64 {
        // same bit order as Free Kinetics' QuantizedVals
        let (mut val, mut left, mut ce, mut cb) = (0u64, n, 0usize, self.eb.min(n));
        while left > 0 { val = (val << cb) | (self.a[ce] & ((1u64 << cb) - 1)); left -= cb; ce += 1; cb = self.bpe.min(left); }
        let mut k = n;
        while k > 0 { let c = k.min(self.eb); self.eb -= c; k -= c; if self.eb == 0 { self.a.remove(0); self.eb = self.bpe; } else { self.a[0] >>= c; } }
        val
    }
}
fn nrm(n: u32, v: u64) -> f64 { (v as f64 - 8.0) / (((1u64 << n) - 1 - 15) as f64) }
fn sign14(v: u64) -> f64 { if v & (1 << 13) != 0 { -((((v & 0x3FFF) ^ 0x3FFF) + 1) as f64 / 8192.0) } else { v as f64 / 8191.0 } }
fn dsign14(v: u64) -> f64 { (2.0 * sign14(v)).min(1.0) }
pub fn key_size(t: u8) -> usize { match t { 1 => 12, 2 => 16, 3 => 16, 4 => 8, 5 => 4, 6 => 8, 7 => 4, 11 | 12 | 13 => 4, 14 => 6, 15 => 5, _ => 0 } }

fn decode(d: &[u8], t: u8, bo: usize, bs: usize, basis: [f64; 4], bnd: usize) -> Result<Vec<(u32, [f64; 4])>, String> {
    if t == 1 || t == 2 || bs == 0 { return Ok(vec![(0, basis)]); }
    let sz = key_size(t); if sz == 0 { return Err(format!("unknown track type {}", t)); }
    let (mut mult, mut add) = ([0f64; 4], [0f64; 4]);
    if bnd != 0 { for c in 0..4 { mult[c] = f32_at(d, bnd + 4 * c) as f64; add[c] = f32_at(d, bnd + 16 + 4 * c) as f64; } }
    let lerp = |v: [f64; 4]| { let mut o = [0f64; 4]; for c in 0..4 { o[c] = v[c] * mult[c] + add[c]; } o };
    let mut out = vec![];
    let mut o = bo;
    while o + sz <= bo + bs {
        let k = match t {
            3 => (u32_at(d, o + 12), [f32_at(d, o) as f64, f32_at(d, o + 4) as f64, f32_at(d, o + 8) as f64, 0.0]),
            4 => { let v: Vec<u64> = (0..4).map(|c| u16_at(d, o + 2 * c) as u64).collect(); (v[3] as u32, lerp([nrm(16, v[0]), nrm(16, v[1]), nrm(16, v[2]), 0.0])) }
            5 => { let v: Vec<u64> = (0..4).map(|c| d[o + c] as u64).collect(); (v[3] as u32, lerp([nrm(8, v[0]), nrm(8, v[1]), nrm(8, v[2]), 0.0])) }
            6 => { let mut q = Qv::new(vec![u64_at(d, o)], 64); let (w, z, y, x) = (dsign14(q.take(14)), dsign14(q.take(14)), dsign14(q.take(14)), dsign14(q.take(14))); (q.take(8) as u32, [x, y, z, w]) }
            7 => { let mut q = Qv::new(vec![u32_at(d, o) as u64], 32); let (w, z, y, x) = (nrm(7, q.take(7)), nrm(7, q.take(7)), nrm(7, q.take(7)), nrm(7, q.take(7))); (q.take(4) as u32, lerp([x, y, z, w])) }
            11 | 12 | 13 => {
                let mut q = Qv::new(vec![u32_at(d, o) as u64], 32); let var = (t - 11) as usize; let mut c = [0f64; 4];
                for i in 0..3 { if i == var { c[i] = nrm(14, q.take(14)); } }
                c[3] = nrm(14, q.take(14)); (q.take(4) as u32, lerp(c))
            }
            14 => { let mut q = Qv::new((0..3).map(|c| u16_at(d, o + 2 * c) as u64).collect(), 16); let v = [nrm(11, q.take(11)), nrm(11, q.take(11)), nrm(11, q.take(11)), nrm(11, q.take(11))]; (q.take(4) as u32, lerp(v)) }
            15 => { let mut q = Qv::new((0..5).map(|c| d[o + c] as u64).collect(), 8); let v = [nrm(9, q.take(9)), nrm(9, q.take(9)), nrm(9, q.take(9)), nrm(9, q.take(9))]; (q.take(4) as u32, lerp(v)) }
            _ => unreachable!(),
        };
        out.push(k); o += sz;
    }
    Ok(out)
}

impl Lmt {
    pub fn read(data: Vec<u8>) -> Result<Lmt, String> {
        if data.len() < 0x10 || &data[0..4] != b"LMT\0" { return Err("not a MHW motion (.lmt) file".into()); }
        let n = u16_at(&data, 6) as usize;
        if 0x10 + 8 * n > data.len() { return Err("damaged motion file (entry table past the end)".into()); }
        let offsets = (0..n).map(|i| u64_at(&data, 0x10 + 8 * i)).collect();
        Ok(Lmt { data, offsets })
    }
    pub fn entry(&self, e: usize) -> Result<Option<Entry>, String> {
        let d = &self.data; let o = match self.offsets.get(e) { Some(&o) if o != 0 => o as usize, _ => return Ok(None) };
        let bad = || format!("damaged motion file (entry {})", e);
        let fits = |a: usize, n: usize| a.checked_add(n).map_or(false, |x| x <= d.len());
        if !fits(o, 0x60) { return Err(bad()); }
        let (tl, tc, fc) = (u64_at(d, o) as usize, u32_at(d, o + 8) as usize, u32_at(d, o + 12));
        let lp = u32_at(d, o + 16) as i32; let timl = u64_at(d, o + 0x58);
        if tc > 4096 || !fits(tl, tc * 0x30) { return Err(bad()); }
        let mut tracks = vec![];
        for i in 0..tc {
            let a = tl + i * 0x30;
            let (bt, us, bone) = (d[a], d[a + 1], u32_at(d, a + 4) as i32);
            let (bs, bo) = (u32_at(d, a + 12) as usize, u64_at(d, a + 16) as usize);
            let basis = [f32_at(d, a + 24) as f64, f32_at(d, a + 28) as f64, f32_at(d, a + 32) as f64, f32_at(d, a + 36) as f64];
            let bnd = u64_at(d, a + 40) as usize;
            if (bs != 0 && !fits(bo, bs)) || (bnd != 0 && !fits(bnd, 32)) { return Err(bad()); }
            let b = if bt == 2 { basis } else { [basis[0], basis[1], basis[2], 0.0] };
            tracks.push(Track { btype: bt, usage: us, bone, keys: decode(d, bt, bo, bs, b, bnd)? });
        }
        Ok(Some(Entry { frames: fc, loop_frame: lp, timl, tracks }))
    }
}

/// value at frame f: linear between keys (each key holds `delta` frames until the next); rotations normalised lerp
pub fn sample(keys: &[(u32, [f64; 4])], f: f64) -> [f64; 4] {
    let mut t = 0f64;
    for i in 0..keys.len() {
        let (dl, v) = keys[i];
        if i + 1 == keys.len() || f < t + dl as f64 {
            if i + 1 == keys.len() || dl == 0 { return v; }
            let k = ((f - t) / dl as f64).max(0.0); let w = keys[i + 1].1;
            return [v[0] + (w[0] - v[0]) * k, v[1] + (w[1] - v[1]) * k, v[2] + (w[2] - v[2]) * k, v[3] + (w[3] - v[3]) * k];
        }
        t += dl as f64;
    }
    keys.last().map(|k| k.1).unwrap_or([0.0; 4])
}
pub fn sample_q(keys: &[(u32, [f64; 4])], f: f64) -> Q { let v = sample(keys, f); Q::new(v[0], v[1], v[2], v[3]).normalize() }
pub fn sample_v(keys: &[(u32, [f64; 4])], f: f64) -> V3 { let v = sample(keys, f); [v[0], v[1], v[2]] }

// ------------------------------------------------------------------ writing

/// one output track: rotation keys (usage 0) or translation keys (usage 1), one value per step of `step` frames
/// PosKeys: explicit (frame, value) keys, written as float keys at those frames (face channel)
#[derive(Clone)]
pub enum Out { Rot(i32, Vec<Q>), Pos(i32, Vec<V3>), PosKeys(i32, Vec<(u32, V3)>) }

fn enc_sign14(t: f64) -> u64 {
    // inverse of dsign14 for t in [-1, 1]: try the neighbouring codes, keep the closest
    let h = (t / 2.0).clamp(-0.5, 0.5);
    let mut best = (0u64, f64::MAX);
    let mut try_code = |c: u64| { let e = (dsign14(c) - t).abs(); if e < best.1 { best = (c, e); } };
    if h >= 0.0 { let k = (h * 8191.0).round() as i64; for d in -1..=1 { let c = k + d; if (0..8192).contains(&c) { try_code(c as u64); } } }
    else { let m = ((-h) * 8192.0).round() as i64 - 1; for d in -1..=1 { let mm = m + d; if (0..8192).contains(&mm) { try_code((mm as u64) ^ 0x3FFF); } } }
    best.0
}

/// keys every `step` frames; identical neighbours folded into longer holds (delta up to 255 for rotations)
fn key_list<T: Copy>(vals: &[T], step: u32, same: impl Fn(&T, &T) -> bool, max_delta: u32) -> Vec<(u32, T)> {
    let mut out: Vec<(u32, T)> = vec![];
    let mut i = 0;
    while i < vals.len() {
        let mut j = i + 1;
        // drop keys that sit on a straight hold (same value before and after)
        while j + 1 < vals.len() && same(&vals[i], &vals[j]) && same(&vals[j], &vals[j + 1]) && (j - i + 1) as u32 * step <= max_delta { j += 1; }
        let delta = if j < vals.len() { (j - i) as u32 * step } else { 0 };
        out.push((delta, vals[i])); i = j;
    }
    out
}

/// build a new entry and append it; `base_slot` gives the header (flags, timeline); offsets[slot] points at the new entry
pub fn add_entry(lmt: &Lmt, slot: usize, base_slot: usize, frames: u32, loop_frame: i32, step: u32, tracks: &[Out], sounds: &[(u16, u32, u32)]) -> Result<Vec<u8>, String> {
    let mut d = lmt.data.clone();
    if slot >= lmt.offsets.len() { return Err(format!("gesture slot {} does not exist", slot)); }
    let bo = lmt.offsets.get(base_slot).copied().unwrap_or(0) as usize;
    if bo == 0 { return Err(format!("gesture slot {} has no entry to copy settings from", base_slot)); }
    while d.len() % 16 != 0 { d.push(0); }
    let eo = d.len();
    let tl = eo + 0x60;
    let mut buf_at = tl + 0x30 * tracks.len();
    while buf_at % 16 != 0 { buf_at += 1; }
    let mut trk = vec![0u8; 0x30 * tracks.len()];
    let mut bufs: Vec<u8> = vec![];
    for (i, t) in tracks.iter().enumerate() {
        let r = &mut trk[i * 0x30..(i + 1) * 0x30];
        let (bone, usage) = match t { Out::Rot(b, _) => (*b, 0u8), Out::Pos(b, _) | Out::PosKeys(b, _) => (*b, 1u8) };
        r[1] = usage; r[2] = 0; r[3] = 205; r[4..8].copy_from_slice(&bone.to_le_bytes()); r[8..12].copy_from_slice(&1f32.to_le_bytes());
        let (btype, basis, data): (u8, [f32; 4], Vec<u8>) = match t {
            Out::Rot(_, qs) => {
                let qs: Vec<Q> = qs.iter().map(|q| if q.w < 0.0 { q.neg() } else { *q }).collect();
                let keys = if qs.iter().all(|q| q.dot(qs[0]) > 0.99999999) { vec![(0, qs[0])] } else { key_list(&qs, step, |a, b| a.dot(*b) > 0.99999999, 255) };
                if keys.len() == 1 { let q = keys[0].1; (2, [q.x as f32, q.y as f32, q.z as f32, q.w as f32], vec![]) }
                else {
                    let mut v = vec![];
                    for (dl, q) in &keys {
                        let x = enc_sign14(q.w) | enc_sign14(q.z) << 14 | enc_sign14(q.y) << 28 | enc_sign14(q.x) << 42 | (*dl as u64) << 56;
                        v.extend_from_slice(&x.to_le_bytes());
                    }
                    let q = keys[0].1; (6, [q.x as f32, q.y as f32, q.z as f32, q.w as f32], v)
                }
            }
            Out::PosKeys(_, ks) => {
                // the game reads keys until a zero frame step, which must sit on the last frame: hold the last face to the end
                let mut ks: Vec<(u32, V3)> = ks.iter().copied().filter(|k| k.0 <= frames).collect();
                if ks.is_empty() { return Err("face track has no keys".into()); }
                if let Some(&(f, p)) = ks.last() { if f < frames { ks.push((frames, p)); } }
                let mut v = vec![];
                for (i, (f, p)) in ks.iter().enumerate() {
                    let dl = if i + 1 < ks.len() { ks[i + 1].0 - f } else { 0 };
                    for c in 0..3 { v.extend_from_slice(&(p[c] as f32).to_le_bytes()); } v.extend_from_slice(&dl.to_le_bytes());
                }
                let p = ks[0].1; (3, [p[0] as f32, 10.01, 0.0, 0.0], v)
            }
            Out::Pos(_, ps) => {
                let same = |a: &V3, b: &V3| (0..3).all(|c| (a[c] - b[c]).abs() < 1e-5);
                let keys = if ps.iter().all(|p| same(p, &ps[0])) { vec![(0, ps[0])] } else { key_list(ps, step, same, u32::MAX) };
                if keys.len() == 1 { let p = keys[0].1; (1, [p[0] as f32, p[1] as f32, p[2] as f32, 1.0], vec![]) }
                else {
                    let mut v = vec![];
                    for (dl, p) in &keys { for c in 0..3 { v.extend_from_slice(&(p[c] as f32).to_le_bytes()); } v.extend_from_slice(&dl.to_le_bytes()); }
                    let p = keys[0].1; (3, [p[0] as f32, p[1] as f32, p[2] as f32, 1.0], v)
                }
            }
        };
        r[0] = btype;
        r[12..16].copy_from_slice(&(data.len() as u32).to_le_bytes());
        let off = if data.is_empty() { 0u64 } else { (buf_at + bufs.len()) as u64 };
        r[16..24].copy_from_slice(&off.to_le_bytes());
        for c in 0..4 { r[24 + 4 * c..28 + 4 * c].copy_from_slice(&basis[c].to_le_bytes()); }
        bufs.extend_from_slice(&data);
        while bufs.len() % 4 != 0 { bufs.push(0); }
    }
    let mut hdr = [0u8; 0x60]; hdr.copy_from_slice(&d[bo..bo + 0x60]);
    hdr[0..8].copy_from_slice(&(tl as u64).to_le_bytes());
    hdr[8..12].copy_from_slice(&(tracks.len() as u32).to_le_bytes());
    // frame count = last key + 1: every key stream ends (zero step) on the clip's last frame, like the game's own files
    hdr[12..16].copy_from_slice(&(frames + 1).to_le_bytes());
    // flags2 bit 0 = "track table already relocated by an earlier entry": ours is a fresh table, so clear it.
    // If a later entry shared the old table, it now has to relocate that table itself.
    let base_first = hdr[0x43] & 0x01 == 0;
    hdr[0x43] &= !0x01;
    let old_tl = u64::from_le_bytes(d[bo..bo + 8].try_into().unwrap());
    for (i, &o) in lmt.offsets.iter().enumerate() {
        let o = o as usize;
        if i == slot || o == 0 || o + 0x60 > d.len() { continue; }
        if u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) == old_tl && d[o + 0x43] & 0x01 != 0 && i > base_slot && base_first { d[o + 0x43] &= !0x01; break; }
    }
    hdr[16..20].copy_from_slice(&loop_frame.to_le_bytes());
    d.extend_from_slice(&hdr);
    d.extend_from_slice(&trk);
    while d.len() < buf_at { d.push(0); }
    d.extend_from_slice(&bufs);
    while d.len() % 16 != 0 { d.push(0); }
    if !sounds.is_empty() {
        // our own timeline: the base gesture's, with its prop sounds (EventGroup03) replaced by ours
        let at = d.len();
        let base_timl = u64::from_le_bytes(lmt.data[bo + 0x58..bo + 0x60].try_into().unwrap()) as usize;
        let t = timl_with_sounds(&lmt.data, base_timl, at, frames, loop_frame, sounds)?;
        d.extend_from_slice(&t);
        while d.len() % 16 != 0 { d.push(0); }
        d[eo + 0x58..eo + 0x60].copy_from_slice(&(at as u64).to_le_bytes());
        d[eo + 0x43] &= !0x08; // flags2 bit 3 = "timeline already resolved by an earlier entry": ours is new
    }
    d[0x10 + 8 * slot..0x18 + 8 * slot].copy_from_slice(&(eo as u64).to_le_bytes());
    Ok(d)
}

// ------------------------------------------------------------------ timeline (TIML) with sounds

/// nTimelineParam::nWwiseTimeline::EventGroup03 (one-shot player prop sounds): a base gesture's own type, dropped when we add ours
/// (type hash = !crc32 & 0x7fffffff, field hash = !crc32)
const EVENT_GROUP03: u32 = 0x40c9_9b18;
/// EventLoop: a sound held while its mFlag bit is on; the game releases it when the bit goes off or the motion ends / is cancelled.
/// Slots E, G, H are the ones vanilla gestures use for pl_prop_cmn sounds; D and C after them.
const EVENT_LOOP: u32 = 0x2400_6667;
const LOOP_REQ: [(u32, u32, u32); 5] = [(0xe120_bd27, 0xe3ba_6337, 16), (0x0f2e_dc0b, 0x0db4_021b, 64), (0x9f91_c19a, 0x9d0b_1f8a, 128), (0x9627_8db1, 0x94bd_53a1, 8), (0x0843_1812, 0x0ad9_c602, 4)];
const M_FLAG: u32 = 0x08fd_20a6;
struct TType { hash: u32, check: i32, fields: Vec<(u32, i32, Vec<[u8; 20]>)> }
fn key(value: u32, cl: u32, frame: f32, interp: u16) -> [u8; 20] {
    let mut k = [0u8; 20];
    k[0..4].copy_from_slice(&value.to_le_bytes()); k[4..8].copy_from_slice(&cl.to_le_bytes()); k[12..16].copy_from_slice(&frame.to_le_bytes());
    k[16..18].copy_from_slice(&interp.to_le_bytes()); k[18..20].copy_from_slice(&1u16.to_le_bytes());
    k
}
/// a new embedded timeline written at file offset `at`: the types of the timeline at `base` (0 = none) except its sound types
/// (EventGroup03, EventLoop), plus one EventLoop holding sound k (ReqNo sounds[k].0) from game frame sounds[k].1 to sounds[k].2 (up to 5)
pub fn timl_with_sounds(d: &[u8], base: usize, at: usize, frames: u32, loop_frame: i32, sounds: &[(u16, u32, u32)]) -> Result<Vec<u8>, String> {
    let rd = |o: usize, n: usize| -> Result<&[u8], String> { d.get(o..o + n).ok_or_else(|| "timeline out of range".to_string()) };
    let u32_ = |o: usize| -> Result<u32, String> { Ok(u32::from_le_bytes(rd(o, 4)?.try_into().unwrap())) };
    let u64_ = |o: usize| -> Result<usize, String> { Ok(u64::from_le_bytes(rd(o, 8)?.try_into().unwrap()) as usize) };
    let (mut a, mut b, mut lc, mut label) = (0u32, 0u32, 0u32, 0u32);
    let mut types: Vec<TType> = vec![];
    if base != 0 {
        let (tto, tc) = (u64_(base)?, u64_(base + 8)?);
        a = u32_(base + 16)?; b = u32_(base + 20)?; lc = u32_(base + 32)?; label = u32_(base + 36)?;
        for i in 0..tc {
            let r = tto + 24 * i;
            let (tfo, tfc, th, chk) = (u64_(r)?, u64_(r + 8)?, u32_(r + 16)?, u32_(r + 20)? as i32);
            if th == EVENT_GROUP03 || th == EVENT_LOOP { continue; }
            let mut fields = vec![];
            for j in 0..tfc {
                let f = tfo + 24 * j;
                let (kfo, kc, dh, dt) = (u64_(f)?, u64_(f + 8)?, u32_(f + 16)?, u32_(f + 20)? as i32);
                let keys = (0..kc).map(|k| rd(kfo + 20 * k, 20).map(|x| <[u8; 20]>::try_from(x).unwrap())).collect::<Result<Vec<_>, _>>()?;
                fields.push((dh, dt, keys));
            }
            types.push(TType { hash: th, check: chk, fields });
        }
    }
    let sounds = &sounds[..sounds.len().min(5)];
    // each sound: ReqNo + ReleaseTime (ms fade when stopped) in its slot, its mFlag bit on from its start to its end
    let mut fields: Vec<(u32, i32, Vec<[u8; 20]>)> = vec![];
    for (k, s) in sounds.iter().enumerate() { fields.push((LOOP_REQ[k].0, 1, vec![key(s.0 as u32, 0, 0.0, 1)])); fields.push((LOOP_REQ[k].1, 1, vec![key(150, 0, 0.0, 1)])); }
    let all: u32 = (0..sounds.len()).map(|k| LOOP_REQ[k].2).sum();
    let span = |s: &(u16, u32, u32)| (s.1.max(1).min(frames.max(1)), s.2.min(frames.max(1)));
    let mut cuts: Vec<u32> = vec![0]; for s in sounds { let (a, b) = span(s); cuts.push(a); cuts.push(b); }
    cuts.sort(); cuts.dedup();
    let mut flag: Vec<[u8; 20]> = vec![]; let mut last = u32::MAX;
    for f in cuts {
        let bits: u32 = sounds.iter().enumerate().filter(|(_, s)| { let (a, b) = span(s); a <= f && f < b }).map(|(k, _)| LOOP_REQ[k].2).sum();
        if bits != last { flag.push(key(bits, all, f as f32, 5)); last = bits; }
    }
    fields.push((M_FLAG, 1, flag));
    types.push(TType { hash: EVENT_LOOP, check: 0, fields });
    // layout: header, type table, each type's field table, each field's keys (all 16-aligned), offsets absolute in the file
    let al = |x: usize| (x + 15) & !15;
    let mut pos = al(0x30 + 24 * types.len());
    let mut tf_at = vec![]; for t in &types { tf_at.push(pos); pos = al(pos + 24 * t.fields.len()); }
    let mut kf_at = vec![]; for t in &types { let mut v = vec![]; for f in &t.fields { v.push(pos); pos = al(pos + 20 * f.2.len()); } kf_at.push(v); }
    let mut o = vec![0u8; pos];
    let put = |o: &mut Vec<u8>, p: usize, b: &[u8]| o[p..p + b.len()].copy_from_slice(b);
    put(&mut o, 0, &((at + 0x30) as u64).to_le_bytes()); put(&mut o, 8, &(types.len() as u64).to_le_bytes());
    put(&mut o, 16, &a.to_le_bytes()); put(&mut o, 20, &b.to_le_bytes());
    put(&mut o, 24, &(frames as f32).to_le_bytes()); put(&mut o, 28, &(if loop_frame >= 0 { loop_frame as f32 } else { -1.0f32 }).to_le_bytes());
    put(&mut o, 32, &lc.to_le_bytes()); put(&mut o, 36, &label.to_le_bytes());
    for (i, t) in types.iter().enumerate() {
        let r = 0x30 + 24 * i;
        put(&mut o, r, &((at + tf_at[i]) as u64).to_le_bytes()); put(&mut o, r + 8, &(t.fields.len() as u64).to_le_bytes());
        put(&mut o, r + 16, &t.hash.to_le_bytes()); put(&mut o, r + 20, &t.check.to_le_bytes());
        for (j, f) in t.fields.iter().enumerate() {
            let r = tf_at[i] + 24 * j;
            put(&mut o, r, &((at + kf_at[i][j]) as u64).to_le_bytes()); put(&mut o, r + 8, &(f.2.len() as u64).to_le_bytes());
            put(&mut o, r + 16, &f.0.to_le_bytes()); put(&mut o, r + 20, &f.1.to_le_bytes());
            for (k, kk) in f.2.iter().enumerate() { put(&mut o, kf_at[i][j] + 20 * k, kk); }
        }
    }
    Ok(o)
}
