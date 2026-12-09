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
struct Part { bones: Vec<Bone>, pos: Vec<[f32; 3]>, nrm: Vec<[f32; 3]>, uv: Vec<[f32; 2]>, inf: Vec<Vec<(u16, f32)>>, tris: Vec<([u32; 3], u16, u32)> }
/// all colour textures sit in one picture (the atlas), so the whole model draws as one mesh in depth order:
/// `rects` = each texture's place in it (u0, v0, du, dv, 0-1), `white` = a white spot for parts without a texture
pub struct Model { parts: Vec<Part>, pub name: String, pub tris: usize, pub atlas: crate::tex::Img, pub rects: Vec<[f32; 4]>, pub white: [f32; 2], pub handle: std::cell::RefCell<Option<eframe::egui::TextureHandle>> }

/// the picture at half size
fn half_img(im: &crate::tex::Img) -> crate::tex::Img {
    let (w, h) = ((im.w / 2).max(1), (im.h / 2).max(1));
    let mut o = vec![0u8; w * h * 4];
    for y in 0..h { for x in 0..w { for c in 0..4 {
        let px = |xx: usize, yy: usize| im.rgba[((yy.min(im.h - 1)) * im.w + xx.min(im.w - 1)) * 4 + c] as u32;
        o[(y * w + x) * 4 + c] = ((px(2 * x, 2 * y) + px(2 * x + 1, 2 * y) + px(2 * x, 2 * y + 1) + px(2 * x + 1, 2 * y + 1) + 2) / 4) as u8;
    } } }
    crate::tex::Img { w, h, rgba: o }
}

/// pack the textures in rows into one picture at most 4096 wide and high (all made smaller until they fit)
fn make_atlas(mut texs: Vec<crate::tex::Img>) -> (crate::tex::Img, Vec<[f32; 4]>, [f32; 2]) {
    const SIDE: usize = 4096; const PAD: usize = 2;
    loop {
        // place: (x, y) per texture, in rows from the tallest
        let mut order: Vec<usize> = (0..texs.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(texs[i].h));
        let mut pos = vec![(0usize, 0usize); texs.len()];
        let (mut x, mut y, mut rowh) = (8usize, 0usize, 8usize); // the first 8x8 is the white spot
        let mut ok = true;
        for &i in &order {
            let (w, h) = (texs[i].w + 2 * PAD, texs[i].h + 2 * PAD);
            if x + w > SIDE { x = 0; y += rowh; rowh = 0; }
            if w > SIDE || y + h > SIDE { ok = false; break; }
            pos[i] = (x + PAD, y + PAD); x += w; rowh = rowh.max(h);
        }
        if !ok { texs = texs.iter().map(half_img).collect(); continue; }
        let hh = (y + rowh).max(8).next_power_of_two().min(SIDE);
        let mut a = crate::tex::Img { w: SIDE, h: hh, rgba: vec![0u8; SIDE * hh * 4] };
        for yy in 0..8 { for xx in 0..8 { a.rgba[(yy * SIDE + xx) * 4..][..4].copy_from_slice(&[255; 4]); } }
        let mut rects = vec![];
        for (i, t) in texs.iter().enumerate() {
            let (px, py) = pos[i];
            // copy with the edge pixels repeated into the padding (no colour bleeding from the neighbours)
            for yy in 0..t.h + 2 * PAD { for xx in 0..t.w + 2 * PAD {
                let sx = (xx as isize - PAD as isize).clamp(0, t.w as isize - 1) as usize; let sy = (yy as isize - PAD as isize).clamp(0, t.h as isize - 1) as usize;
                let d = ((py + yy - PAD) * SIDE + px + xx - PAD) * 4;
                a.rgba[d..d + 4].copy_from_slice(&t.rgba[(sy * t.w + sx) * 4..][..4]);
            } }
            // half a pixel in from each edge
            rects.push([(px as f32 + 0.5) / SIDE as f32, (py as f32 + 0.5) / hh as f32, (t.w as f32 - 1.0) / SIDE as f32, (t.h as f32 - 1.0) / hh as f32]);
        }
        return (a, rects, [4.0 / SIDE as f32, 4.0 / hh as f32]);
    }
}
/// one posed triangle: corners, normals, texture coordinates, colour class (0 outfit, 1 skin, 2 hair, 3 eyes), texture (u32::MAX = none)
pub struct PTri { pub p: [[f32; 3]; 3], pub n: [[f32; 3]; 3], pub uv: [[f32; 2]; 3], pub class: u16, pub tex: u32 }

fn half(h: u16) -> f32 {
    let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 }; let e = ((h >> 10) & 31) as i32; let m = (h & 1023) as f32;
    if e == 0 { s * m * 2f32.powi(-24) } else if e == 31 { 0.0 } else { s * (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
}
/// material name hash -> albedo texture path (lower case, '/' separators), from a .mrl3
pub fn mrl_albedo(d: &[u8]) -> std::collections::HashMap<u32, String> {
    let mut out = std::collections::HashMap::new();
    if d.len() < 0x28 || &d[0..4] != b"MRL\0" { return out; }
    let (nm, nt) = (u32_at(d, 0x10) as usize, u32_at(d, 0x14) as usize);
    let (to, mo) = (u64_at(d, 0x18) as usize, u64_at(d, 0x20) as usize);
    if to + 0x110 * nt > d.len() || mo + 0x38 * nm > d.len() { return out; }
    let tex: Vec<String> = (0..nt).map(|i| { let x = &d[to + 0x110 * i + 16..to + 0x110 * (i + 1)]; x[..x.iter().position(|&c| c == 0).unwrap_or(x.len())].iter().map(|&c| (c as char).to_ascii_lowercase()).collect::<String>().replace('\\', "/") }).collect();
    for i in 0..nm {
        let m = mo + 0x38 * i;
        let (hash, bs, bo) = (u32_at(d, m + 4), u32_at(d, m + 0x10) as usize, u64_at(d, m + 0x30) as usize);
        let mut r = bo;
        while r + 16 <= (bo + bs).min(d.len()) && (0xc0..=0xc2).contains(&d[r]) {
            if d[r] == 0xc2 && u32_at(d, r + 4) == 0x52ad9000 { let v = u64_at(d, r + 8) as usize; if v >= 1 && v <= nt { out.insert(hash, tex[v - 1].clone()); } }
            r += 16;
        }
    }
    out
}
fn name_hash(n: &[u8]) -> u32 { !crate::zipw::crc32(n) }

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

fn read_part(d: &[u8], h: &Hunter, albedo: &dyn Fn(u32) -> u32) -> Result<Part, String> {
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
    let mraw = |m: usize| -> Vec<u8> { if m >= nmat || mo + 128 * (m + 1) > d.len() { return vec![]; } let x = &d[mo + 128 * m..mo + 128 * m + 128]; x[..x.iter().position(|&c| c == 0).unwrap_or(128)].to_vec() };
    let mname = |m: usize| -> String { mraw(m).iter().map(|&c| (c as char).to_ascii_lowercase()).collect() };
    let mut pos = vec![]; let mut nrm = vec![]; let mut uv = vec![]; let mut inf = vec![]; let mut tris = vec![];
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
        let texi = albedo(name_hash(&mraw(mat as usize)));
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
            let sn = |o: usize| row[o] as i8 as f32 / 127.0;
            nrm.push([sn(12), sn(13), sn(14)]);
            uv.push([half(u16_at(row, 20)), half(u16_at(row, 22))]);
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
            tris.push(([base + (x - vsub) as u32, base + (y - vsub) as u32, base + (z - vsub) as u32], mat, texi));
        }
    }
    Ok(Part { bones, pos, nrm, uv, inf, tris })
}

impl Model {
    /// a model from a zip, a mod folder or a loose .mod3; a damaged file gives an error, never a crash
    pub fn load(p: &std::path::Path, h: &Hunter) -> Result<Model, String> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Self::load_any(p, h))).unwrap_or_else(|_| Err(format!("{} looks damaged and could not be read", p.display())))
    }
    fn load_any(p: &std::path::Path, h: &Hunter) -> Result<Model, String> {
        if p.is_dir() {
            // a folder named nativePC is named after the folder holding it
            let nm = if p.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("nativepc")).unwrap_or(false) { p.parent().unwrap_or(p) } else { p };
            return Self::from_files(folder_files(p, None)?, h, nm.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default());
        }
        let d = std::fs::read(p).map_err(|e| e.to_string())?;
        if d.starts_with(b"MOD\0") {
            // a loose .mod3: look for its .mrl3 and textures from the mod's root folder (nativePC, else 6 folders up)
            let root = p.ancestors().skip(1).find(|a| a.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("nativepc")).unwrap_or(false))
                .or_else(|| p.ancestors().nth(6)).or(p.parent()).unwrap_or(p).to_path_buf();
            if let Ok(f) = folder_files(&root, Some(p)) { if let Ok(m) = Self::from_files(f, h, p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default()) { return Ok(m); } }
            return Self::from_files(vec![(String::new(), d)], h, p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default());
        }
        let files: Vec<(String, Vec<u8>)> = crate::zipw::read_zip(&d)?;
        Self::from_files(files, h, p.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default())
    }
    pub fn from_files(files: Vec<(String, Vec<u8>)>, h: &Hunter, name: String) -> Result<Model, String> {
        let norm = |n: &str| n.to_lowercase().replace('\\', "/");
        let mut texs: Vec<crate::tex::Img> = vec![]; let mut cache: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
        let mut parts: Vec<Part> = vec![];
        for (n, x) in &files {
            let ln = norm(n);
            let ok = n.is_empty() || (ln.ends_with(".mod3") && (ln.contains("pl/") || ln.contains("npc/")) && !ln.contains("/otomo/") && !ln.contains("_lid"));
            if !ok || !x.starts_with(b"MOD\0") { continue; }
            let mrl = files.iter().find(|(m, _)| norm(m) == ln.replace(".mod3", ".mrl3")).map(|x| mrl_albedo(&x.1)).unwrap_or_default();
            let mut want: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
            for (hash, path) in &mrl {
                let idx = *cache.entry(path.clone()).or_insert_with(|| {
                    let tail = format!("{}.tex", path);
                    files.iter().find(|(m, _)| norm(m).ends_with(&tail)).and_then(|(_, t)| crate::tex::decode(t, 1024)).map(|im| { texs.push(im); texs.len() as u32 - 1 }).unwrap_or(u32::MAX)
                });
                want.insert(*hash, idx);
            }
            if let Ok(pt) = read_part(x, h, &|hash| want.get(&hash).copied().unwrap_or(u32::MAX)) { if !pt.tris.is_empty() { parts.push(pt); } }
        }
        parts.sort_by_key(|x| std::cmp::Reverse(x.bones.len()));
        if parts.is_empty() { return Err("no hunter model (.mod3) inside".into()); }
        let tris = parts.iter().map(|x| x.tris.len()).sum();
        let (atlas, rects, white) = make_atlas(texs);
        Ok(Model { parts, name, tris, atlas, rects, white, handle: std::cell::RefCell::new(None) })
    }

    /// built-in NPC models (body, face, hair + colour textures): 1 = the Admiral (npc019), 2 = the Handler (npc026)
    pub fn builtin(h: &Hunter, which: u8) -> Model {
        let files = crate::gamedata::get().npc[if which == 2 { 1 } else { 0 }].clone();
        Self::from_files(files, h, if which == 2 { "Handler" } else { "Admiral" }.into()).expect("built-in model")
    }

    /// face: expression bones (id -> turn, move from the neutral face, scale), from faces::FaceLib
    pub fn posed(&self, h: &Hunter, hp: &HPose, face: &crate::faces::FacePose) -> Vec<PTri> {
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
            let mut v: Vec<[f32; 3]> = Vec::with_capacity(part.pos.len());
            let mut nv: Vec<[f32; 3]> = Vec::with_capacity(part.pos.len());
            for ((p, n), inf) in part.pos.iter().zip(&part.nrm).zip(&part.inf) {
                if inf.is_empty() { v.push(*p); nv.push(*n); continue; }
                let mut s = [0.0f32; 3]; let mut sn = [0.0f32; 3]; let mut tw = 0.0;
                for &(b, wt) in inf {
                    let m = &skin[b as usize];
                    let q = m.ap(*p); let r = Xf { r: m.r, t: [0.0; 3] }.ap(*n);
                    for c in 0..3 { s[c] += q[c] * wt; sn[c] += r[c] * wt; } tw += wt;
                }
                if tw > 0.0 { for c in 0..3 { s[c] /= tw; } }
                let l = (sn[0] * sn[0] + sn[1] * sn[1] + sn[2] * sn[2]).sqrt().max(1e-6);
                v.push(s); nv.push([sn[0] / l, sn[1] / l, sn[2] / l]);
            }
            for (t, m, tx) in &part.tris {
                let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
                out.push(PTri { p: [v[a], v[b], v[c]], n: [nv[a], nv[b], nv[c]], uv: [part.uv[a], part.uv[b], part.uv[c]], class: *m, tex: *tx });
            }
        }
        out
    }
}

/// model files under a mod folder (names relative to it, like inside a zip): every .mod3 (or only `only`), their .mrl3 and the textures those use
fn folder_files(root: &std::path::Path, only: Option<&std::path::Path>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut all: Vec<(String, std::path::PathBuf)> = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p); continue; }
            let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            let l = rel.to_lowercase();
            if l.ends_with(".mod3") || l.ends_with(".mrl3") || l.ends_with(".tex") { all.push((rel, p)); }
        }
    }
    // a model outside pl/ or npc/ folders still counts
    let fix = |r: &str| { let l = r.to_lowercase(); if l.contains("pl/") || l.contains("npc/") { r.to_string() } else { format!("pl/{}", r) } };
    let mut out: Vec<(String, Vec<u8>)> = vec![];
    let mods: Vec<&(String, std::path::PathBuf)> = all.iter().filter(|(r, p)| r.to_lowercase().ends_with(".mod3") && only.map(|o| o == p.as_path()).unwrap_or(true)).collect();
    if mods.is_empty() { return Err("no model (.mod3) in that folder".into()); }
    let mut want: Vec<String> = vec![];
    for (r, p) in mods {
        out.push((fix(r), std::fs::read(p).map_err(|e| e.to_string())?));
        let mr = r[..r.len() - 5].to_lowercase() + ".mrl3";
        if let Some((r2, p2)) = all.iter().find(|(x, _)| x.to_lowercase() == mr) {
            let d = std::fs::read(p2).map_err(|e| e.to_string())?;
            for t in mrl_albedo(&d).values() { want.push(format!("{}.tex", t.to_lowercase().replace('\\', "/"))); }
            out.push((fix(r2), d));
        }
    }
    for (r, p) in &all {
        let l = r.to_lowercase();
        if want.iter().any(|w| l.ends_with(w.as_str())) { if let Ok(d) = std::fs::read(p) { out.push((fix(r), d)); } }
    }
    Ok(out)
}
