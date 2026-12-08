//! A character model (the .mod3 files of an armor mod zip) skinned to the hunter pose, for the preview.
//! Nothing here is written back; the files are only read.
use crate::math::*;
use crate::retarget::{HPose, Hunter};

/// rotation (columns) + translation: p' = r p + t
#[derive(Clone, Copy)]
pub struct Xf { pub r: [[f32; 3]; 3], pub t: [f32; 3] }
impl Xf {
    pub const I: Xf = Xf { r: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t: [0.0; 3] };
    pub fn ap(&self, p: [f32; 3]) -> [f32; 3] {
        let r = &self.r;
        [r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2] + self.t[0],
         r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2] + self.t[1],
         r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2] + self.t[2]]
    }
    /// self after b: (self ∘ b)(p) = self(b(p))
    pub fn then(&self, b: &Xf) -> Xf {
        let mut r = [[0.0f32; 3]; 3];
        for i in 0..3 { for j in 0..3 { r[i][j] = (0..3).map(|k| self.r[i][k] * b.r[k][j]).sum(); } }
        Xf { r, t: self.ap(b.t) }
    }
    /// a mod3 matrix (row-vector convention, translation in the last row)
    fn from_file(d: &[u8], o: usize) -> Xf {
        let m = |i: usize, j: usize| f32::from_le_bytes(d[o + 16 * i + 4 * j..o + 16 * i + 4 * j + 4].try_into().unwrap());
        let mut r = [[0.0f32; 3]; 3];
        for i in 0..3 { for j in 0..3 { r[j][i] = m(i, j); } }
        Xf { r, t: [m(3, 0), m(3, 1), m(3, 2)] }
    }
    fn from_q(q: Q, t: V3) -> Xf {
        let c = |v: V3| { let x = q.rot(v); [x[0] as f32, x[1] as f32, x[2] as f32] };
        let (a, b, e) = (c([1.0, 0.0, 0.0]), c([0.0, 1.0, 0.0]), c([0.0, 0.0, 1.0]));
        Xf { r: [[a[0], b[0], e[0]], [a[1], b[1], e[1]], [a[2], b[2], e[2]]], t: [t[0] as f32, t[1] as f32, t[2] as f32] }
    }
}

struct Bone { id: i32, parent: Option<usize>, local: Xf, inv: Xf, hunter: Option<usize> }
struct Part { bones: Vec<Bone>, pos: Vec<[f32; 3]>, inf: Vec<Vec<(u16, f32)>>, tris: Vec<([u32; 3], u16)> }
pub struct Model { parts: Vec<Part>, pub name: String, pub tris: usize }

fn u16_at(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
fn u32_at(d: &[u8], o: usize) -> u32 { u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) }
fn u64_at(d: &[u8], o: usize) -> u64 { u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) }

/// (uv sets, weights per vertex) of the vertex layouts hunter armour uses
fn block_kind(bt: u32) -> Option<(usize, usize)> {
    Some(match bt {
        0xf637401c => (1, 4), 0xf471fe45 => (2, 4), 0x3c730760 => (1, 4), 0xb2fc0083 => (2, 4),
        0x81f58067 => (1, 8), 0x83b33e3e => (2, 8), 0x366995a7 => (1, 8), 0xb8e69244 => (2, 8),
        _ => return None,
    })
}

fn read_part(d: &[u8], h: &Hunter) -> Result<Part, String> {
    if d.len() < 0x70 || &d[0..4] != b"MOD\0" { return Err("not a mod3".into()); }
    let (nb, nm) = (u16_at(d, 6) as usize, u16_at(d, 8) as usize);
    let (bo, me, vo, fo) = (u64_at(d, 0x30) as usize, u64_at(d, 0x48) as usize, u64_at(d, 0x50) as usize, u64_at(d, 0x58) as usize);
    if bo + 152 * nb > d.len() || me + 80 * nm > d.len() || vo > d.len() || fo > d.len() { return Err("mod3 offsets out of range".into()); }
    let bones: Vec<Bone> = (0..nb).map(|i| {
        let r = bo + 24 * i; let p = d[r + 2];
        let id = u16_at(d, r) as i32;
        Bone { id, parent: if p == 255 { None } else { Some(p as usize) }, local: Xf::from_file(d, bo + 24 * nb + 64 * i), inv: Xf::from_file(d, bo + 88 * nb + 64 * i), hunter: h.index_of(id) }
    }).collect();
    let (nmat, mo) = (u16_at(d, 10) as usize, u64_at(d, 0x40) as usize);
    let mname = |m: usize| -> String { if m >= nmat || mo + 128 * (m + 1) > d.len() { return String::new(); } let x = &d[mo + 128 * m..mo + 128 * m + 128]; x[..x.iter().position(|&c| c == 0).unwrap_or(128)].iter().map(|&c| (c as char).to_ascii_lowercase()).collect() };
    let mut pos = vec![]; let mut inf = vec![]; let mut tris = vec![];
    for i in 0..nm {
        let hd = &d[me + 80 * i..me + 80 * i + 80];
        let n = u16_at(hd, 2) as usize; let mat = u16_at(hd, 6); let lod = u16_at(hd, 8);
        let bsz = hd[14] as usize;
        let (vsub, voff, bt, f0, fnum, vbase) = (u32_at(hd, 16) as usize, u32_at(hd, 20) as usize, u32_at(hd, 24), u32_at(hd, 28) as usize, u32_at(hd, 32) as usize, u32_at(hd, 36) as usize);
        if lod & 1 == 0 || n == 0 { continue; } // highest detail only
        // shadow-only and effect meshes are not drawn; skin gets its own colour
        let mn = mname(mat as usize);
        if mn.contains("shadow") || mn.contains("vfx") || mn.contains("efx") || mn.contains("invisible") { continue; }
        if mn.contains("fakesphere") { continue; }
        let mat: u16 = if mn.contains("skin") || mn.contains("face") { 1 } else if mn.contains("hair") { 2 } else if mn.contains("eye") { 3 } else { 0 };
        let Some((uvs, nw)) = block_kind(bt) else { continue };
        let a = vo + voff + bsz * (vsub + vbase);
        if a + n * bsz > d.len() || fo + 2 * (f0 + fnum) > d.len() { continue; }
        let wo = 20 + 4 * uvs; let io = wo + if nw == 4 { 4 } else { 8 };
        let base = pos.len() as u32;
        for k in 0..n {
            let row = &d[a + k * bsz..a + (k + 1) * bsz];
            let f = |o: usize| f32::from_le_bytes(row[o..o + 4].try_into().unwrap());
            pos.push([f(0), f(4), f(8)]);
            let t = u32_at(row, wo);
            let mut ws: Vec<f32> = (0..3).map(|j| ((t >> (10 * j)) & 0x3ff) as f32 / 1023.0).collect();
            if nw == 8 { for j in 0..4 { ws.push(row[wo + 4 + j] as f32 / 255.0); } }
            let s: f32 = ws.iter().sum(); ws.push((1.0 - s).max(0.0));
            inf.push((0..nw).filter(|&j| ws[j] > 0.001 && (row[io + j] as usize) < nb).map(|j| (row[io + j] as u16, ws[j])).collect());
        }
        for t in 0..fnum / 3 {
            let ix = |j: usize| u16_at(d, fo + 2 * (f0 + 3 * t + j)) as usize;
            let (x, y, z) = (ix(0), ix(1), ix(2));
            if x < vsub || y < vsub || z < vsub || x - vsub >= n || y - vsub >= n || z - vsub >= n { continue; }
            tris.push(([base + (x - vsub) as u32, base + (y - vsub) as u32, base + (z - vsub) as u32], mat));
        }
    }
    Ok(Part { bones, pos, inf, tris })
}

impl Model {
    /// every hunter .mod3 in a mod zip (or one .mod3)
    pub fn load(p: &std::path::Path, h: &Hunter) -> Result<Model, String> {
        let d = std::fs::read(p).map_err(|e| e.to_string())?;
        let files: Vec<(String, Vec<u8>)> = if d.starts_with(b"MOD\0") { vec![(String::new(), d)] } else {
            crate::zipw::read_zip(&d)?.into_iter().filter(|(n, _)| {
                let n = n.to_lowercase().replace('\\', "/");
                n.ends_with(".mod3") && (n.contains("/pl/") || n.starts_with("pl/") || n.contains("/npc/")) && !n.contains("/otomo/") && !n.contains("_lid")
            }).collect()
        };
        let mut parts: Vec<Part> = files.iter().filter_map(|(_, x)| read_part(x, h).ok()).filter(|x| !x.tris.is_empty()).collect();
        parts.sort_by_key(|x| std::cmp::Reverse(x.bones.len()));
        if parts.is_empty() { return Err("no hunter model (.mod3) inside".into()); }
        let tris = parts.iter().map(|x| x.tris.len()).sum();
        Ok(Model { parts, name: p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default(), tris })
    }

    /// built-in NPC models (body, face, hair): 1 = the Admiral (npc019), 2 = the Handler (npc026)
    pub fn builtin(h: &Hunter, which: u8) -> Model {
        let files: [&[u8]; 3] = if which == 2 { [include_bytes!("data/handler.mod3"), include_bytes!("data/handler_face.mod3"), include_bytes!("data/handler_hair.mod3")] }
            else { [include_bytes!("data/admiral.mod3"), include_bytes!("data/admiral_face.mod3"), include_bytes!("data/admiral_hair.mod3")] };
        let mut parts: Vec<Part> = files.iter().filter_map(|x| read_part(x, h).ok()).collect();
        parts.sort_by_key(|x| std::cmp::Reverse(x.bones.len()));
        let tris = parts.iter().map(|x| x.tris.len()).sum();
        Model { parts, name: if which == 2 { "Handler" } else { "Admiral" }.into(), tris }
    }

    /// posed triangles: (3 corners, colour: 0 outfit, 1 skin, 2 hair, 3 eyes)
    /// face: expression bones (id -> turn, move from the neutral face, scale), from faces::FaceLib
    pub fn posed(&self, h: &Hunter, hp: &HPose, face: &crate::faces::FacePose) -> Vec<([[f32; 3]; 3], u16)> {
        let mut out = Vec::with_capacity(self.tris);
        // a part whose bone list starts below the root (face, hair, helm) hangs on the posed bone of the same id
        let mut seen: std::collections::HashMap<i32, Xf> = std::collections::HashMap::new();
        for part in &self.parts {
            let mut w: Vec<Xf> = Vec::with_capacity(part.bones.len());
            for b in &part.bones {
                let pw = b.parent.filter(|&q| q < w.len()).map(|q| w[q]).unwrap_or(Xf::I);
                let root = b.parent.filter(|&q| q < w.len()).is_none();
                let x = match b.hunter {
                    _ if root && b.id != 0 && seen.contains_key(&b.id) => seen[&b.id],
                    Some(hi) if b.id == 0 || root => Xf::from_q(hp.wr[hi], hp.wp[hi]),
                    Some(hi) => pw.then(&Xf { r: Xf::from_q(hp.lr[hi], [0.0; 3]).r, t: b.local.t }),
                    None => match face.get(&b.id) {
                        Some((q, dt, sc)) => {
                            let fr = Xf::from_q(*q, [0.0; 3]).r;
                            let mut m = Xf { r: fr, t: [0.0; 3] };
                            for i in 0..3 { for j in 0..3 { m.r[i][j] *= sc[j]; } }
                            let lr = Xf { r: b.local.r, t: [0.0; 3] }.then(&m);
                            pw.then(&Xf { r: lr.r, t: [b.local.t[0] + dt[0], b.local.t[1] + dt[1], b.local.t[2] + dt[2]] })
                        }
                        None => pw.then(&b.local),
                    },
                };
                w.push(x);
            }
            let _ = h;
            for (b, x) in part.bones.iter().zip(&w) { if b.hunter.is_some() { seen.entry(b.id).or_insert(*x); } }
            let skin: Vec<Xf> = part.bones.iter().zip(&w).map(|(b, x)| x.then(&b.inv)).collect();
            let v: Vec<[f32; 3]> = part.pos.iter().zip(&part.inf).map(|(p, inf)| {
                if inf.is_empty() { return *p; }
                let mut s = [0.0f32; 3]; let mut tw = 0.0;
                for &(b, wt) in inf { let q = skin[b as usize].ap(*p); for c in 0..3 { s[c] += q[c] * wt; } tw += wt; }
                if tw > 0.0 { for c in 0..3 { s[c] /= tw; } }
                s
            }).collect();
            for (t, m) in &part.tris { out.push(([v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]], *m)); }
        }
        out
    }
}
