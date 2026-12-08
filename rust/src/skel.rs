//! hunter skeleton from a game body model (.mod3): bone ids, parents, rest offsets (game units, cm)
use crate::bytes::*;
use crate::math::V3;
#[derive(Clone, Debug)]
pub struct HBone { pub id: i32, pub parent: Option<usize>, pub off: V3 }
pub fn read_mod3(d: &[u8]) -> Result<Vec<HBone>, String> {
    if d.len() < 0x40 || &d[0..4] != b"MOD\0" { return Err("not a MHW model (.mod3)".into()); }
    let n = u16_at(d, 6) as usize; let bo = u64_at(d, 0x30) as usize;
    let mut v = vec![];
    for i in 0..n {
        let r = bo + 24 * i; let m = bo + 24 * n + 64 * i;
        let p = d[r + 2];
        v.push(HBone { id: u16_at(d, r) as i32, parent: if p == 255 { None } else { Some(p as usize) }, off: [f32_at(d, m + 48) as f64, f32_at(d, m + 52) as f64, f32_at(d, m + 56) as f64] });
    }
    Ok(v)
}

/// the built-in hunter skeleton (from the game's body model pl119: ids, parents, rest offsets)
pub fn builtin() -> Vec<HBone> {
    let d: &[u8] = include_bytes!("data/hunter_skeleton.bin");
    d.chunks_exact(16).map(|c| {
        let id = i16::from_le_bytes([c[0], c[1]]) as i32; let p = i16::from_le_bytes([c[2], c[3]]);
        let f = |o: usize| f32::from_le_bytes(c[o..o + 4].try_into().unwrap()) as f64;
        HBone { id, parent: if p < 0 { None } else { Some(p as usize) }, off: [f(4), f(8), f(12)] }
    }).collect()
}
