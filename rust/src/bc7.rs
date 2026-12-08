//! BC7 block decoder (all 8 modes), for showing model textures in the preview.
//! Pixels are RGBA u8 in the texture's own (sRGB) space; a block is 16 pixels, row by row.

const W2: [u32; 4] = [0, 21, 43, 64];
const W3: [u32; 8] = [0, 9, 18, 27, 37, 46, 55, 64];
const W4: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

fn weights(bits: u32) -> &'static [u32] { match bits { 2 => &W2, 3 => &W3, _ => &W4 } }

/// 2-subset partitions: bit i set = pixel i in subset 1
pub const P2: [u16; 64] = [
    0xCCCC, 0x8888, 0xEEEE, 0xECC8, 0xC880, 0xFEEC, 0xFEC8, 0xEC80, 0xC800, 0xFFEC, 0xFE80, 0xE800, 0xFFE8, 0xFF00, 0xFFF0, 0xF000,
    0xF710, 0x008E, 0x7100, 0x08CE, 0x008C, 0x7310, 0x3100, 0x8CCE, 0x088C, 0x3110, 0x6666, 0x366C, 0x17E8, 0x0FF0, 0x718E, 0x399C,
    0xAAAA, 0xF0F0, 0x5A5A, 0x33CC, 0x3C3C, 0x55AA, 0x9696, 0xA55A, 0x73CE, 0x13C8, 0x324C, 0x3BDC, 0x6996, 0xC33C, 0x9966, 0x0660,
    0x0272, 0x04E4, 0x4E40, 0x2720, 0xC936, 0x936C, 0x39C6, 0x639C, 0x9336, 0x9CC6, 0x817E, 0xE718, 0xCCF0, 0x0FCC, 0x7744, 0xEE22,
];
pub const A2: [u8; 64] = [
    15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 2, 8, 2, 2, 8, 8, 15, 2, 8, 2, 2, 8, 8, 2, 2,
    15, 15, 6, 8, 2, 8, 15, 15, 2, 8, 2, 2, 2, 15, 15, 6, 6, 2, 6, 8, 15, 15, 2, 2, 15, 15, 15, 15, 15, 2, 2, 15,
];
/// 3-subset partitions, one row of 16 subset numbers each
pub const P3: [[u8; 16]; 64] = [
    [0,0,1,1,0,0,1,1,0,2,2,1,2,2,2,2],[0,0,0,1,0,0,1,1,2,2,1,1,2,2,2,1],[0,0,0,0,2,0,0,1,2,2,1,1,2,2,1,1],[0,2,2,2,0,0,2,2,0,0,1,1,0,1,1,1],
    [0,0,0,0,0,0,0,0,1,1,2,2,1,1,2,2],[0,0,1,1,0,0,1,1,0,0,2,2,0,0,2,2],[0,0,2,2,0,0,2,2,1,1,1,1,1,1,1,1],[0,0,1,1,0,0,1,1,2,2,1,1,2,2,1,1],
    [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2],[0,0,0,0,1,1,1,1,1,1,1,1,2,2,2,2],[0,0,0,0,1,1,1,1,2,2,2,2,2,2,2,2],[0,0,1,2,0,0,1,2,0,0,1,2,0,0,1,2],
    [0,1,1,2,0,1,1,2,0,1,1,2,0,1,1,2],[0,1,2,2,0,1,2,2,0,1,2,2,0,1,2,2],[0,0,1,1,0,1,1,2,1,1,2,2,1,2,2,2],[0,0,1,1,2,0,0,1,2,2,0,0,2,2,2,0],
    [0,0,0,1,0,0,1,1,0,1,1,2,1,1,2,2],[0,1,1,1,0,0,1,1,2,0,0,1,2,2,0,0],[0,0,0,0,1,1,2,2,1,1,2,2,1,1,2,2],[0,0,2,2,0,0,2,2,0,0,2,2,1,1,1,1],
    [0,1,1,1,0,1,1,1,0,2,2,2,0,2,2,2],[0,0,0,1,0,0,0,1,2,2,2,1,2,2,2,1],[0,0,0,0,0,0,1,1,0,1,2,2,0,1,2,2],[0,0,0,0,1,1,0,0,2,2,1,0,2,2,1,0],
    [0,1,2,2,0,1,2,2,0,0,1,1,0,0,0,0],[0,0,1,2,0,0,1,2,1,1,2,2,2,2,2,2],[0,1,1,0,1,2,2,1,1,2,2,1,0,1,1,0],[0,0,0,0,0,1,1,0,1,2,2,1,1,2,2,1],
    [0,0,2,2,1,1,0,2,1,1,0,2,0,0,2,2],[0,1,1,0,0,1,1,0,2,0,0,2,2,2,2,2],[0,0,1,1,0,1,2,2,0,1,2,2,0,0,1,1],[0,0,0,0,2,0,0,0,2,2,1,1,2,2,2,1],
    [0,0,0,0,0,0,0,2,1,1,2,2,1,2,2,2],[0,2,2,2,0,0,2,2,0,0,1,2,0,0,1,1],[0,0,1,1,0,0,1,2,0,0,2,2,0,2,2,2],[0,1,2,0,0,1,2,0,0,1,2,0,0,1,2,0],
    [0,0,0,0,1,1,1,1,2,2,2,2,0,0,0,0],[0,1,2,0,1,2,0,1,2,0,1,2,0,1,2,0],[0,1,2,0,2,0,1,2,1,2,0,1,0,1,2,0],[0,0,1,1,2,2,0,0,1,1,2,2,0,0,1,1],
    [0,0,1,1,1,1,2,2,2,2,0,0,0,0,1,1],[0,1,0,1,0,1,0,1,2,2,2,2,2,2,2,2],[0,0,0,0,0,0,0,0,2,1,2,1,2,1,2,1],[0,0,2,2,1,1,2,2,0,0,2,2,1,1,2,2],
    [0,0,2,2,0,0,1,1,0,0,2,2,0,0,1,1],[0,2,2,0,1,2,2,1,0,2,2,0,1,2,2,1],[0,1,0,1,2,2,2,2,2,2,2,2,0,1,0,1],[0,0,0,0,2,1,2,1,2,1,2,1,2,1,2,1],
    [0,1,0,1,0,1,0,1,0,1,0,1,2,2,2,2],[0,2,2,2,0,1,1,1,0,2,2,2,0,1,1,1],[0,0,0,2,1,1,1,2,0,0,0,2,1,1,1,2],[0,0,0,0,2,1,1,2,2,1,1,2,2,1,1,2],
    [0,2,2,2,0,1,1,1,0,1,1,1,0,2,2,2],[0,0,0,2,1,1,1,2,1,1,1,2,0,0,0,2],[0,1,1,0,0,1,1,0,0,1,1,0,2,2,2,2],[0,0,0,0,0,0,0,0,2,1,1,2,2,1,1,2],
    [0,1,1,0,0,1,1,0,2,2,2,2,2,2,2,2],[0,0,2,2,0,0,1,1,0,0,1,1,0,0,2,2],[0,0,2,2,1,1,2,2,1,1,2,2,0,0,2,2],[0,0,0,0,0,0,0,0,0,0,0,0,2,1,1,2],
    [0,0,0,2,0,0,0,1,0,0,0,2,0,0,0,1],[0,2,2,2,1,2,2,2,0,2,2,2,1,2,2,2],[0,1,0,1,2,2,2,2,2,2,2,2,2,2,2,2],[0,1,1,1,2,0,1,1,2,2,0,1,2,2,2,0],
];
pub const A3B: [u8; 64] = [
    3, 3, 15, 15, 8, 3, 15, 15, 8, 8, 6, 6, 6, 5, 3, 3, 3, 3, 8, 15, 3, 3, 6, 10, 5, 8, 8, 6, 8, 5, 15, 15,
    8, 15, 3, 5, 6, 10, 8, 15, 15, 3, 15, 5, 15, 15, 15, 15, 3, 15, 5, 5, 5, 8, 5, 10, 5, 10, 8, 13, 15, 12, 3, 3,
];
pub const A3C: [u8; 64] = [
    15, 8, 8, 3, 15, 15, 3, 8, 15, 15, 15, 15, 15, 15, 15, 8, 15, 8, 15, 3, 15, 8, 15, 8, 3, 15, 6, 10, 15, 15, 10, 8,
    15, 3, 15, 10, 10, 8, 9, 10, 6, 15, 8, 15, 3, 6, 6, 8, 15, 3, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 3, 15, 15, 8,
];

#[derive(Clone, Copy)]
struct Mode { ns: usize, pb: u32, rb: u32, isb: u32, cb: u32, ab: u32, epb: bool, spb: bool, ib: u32, ib2: u32 }
const MODES: [Mode; 8] = [
    Mode { ns: 3, pb: 4, rb: 0, isb: 0, cb: 4, ab: 0, epb: true, spb: false, ib: 3, ib2: 0 },
    Mode { ns: 2, pb: 6, rb: 0, isb: 0, cb: 6, ab: 0, epb: false, spb: true, ib: 3, ib2: 0 },
    Mode { ns: 3, pb: 6, rb: 0, isb: 0, cb: 5, ab: 0, epb: false, spb: false, ib: 2, ib2: 0 },
    Mode { ns: 2, pb: 6, rb: 0, isb: 0, cb: 7, ab: 0, epb: true, spb: false, ib: 2, ib2: 0 },
    Mode { ns: 1, pb: 0, rb: 2, isb: 1, cb: 5, ab: 6, epb: false, spb: false, ib: 2, ib2: 3 },
    Mode { ns: 1, pb: 0, rb: 2, isb: 0, cb: 7, ab: 8, epb: false, spb: false, ib: 2, ib2: 2 },
    Mode { ns: 1, pb: 0, rb: 0, isb: 0, cb: 7, ab: 7, epb: true, spb: false, ib: 4, ib2: 0 },
    Mode { ns: 2, pb: 6, rb: 0, isb: 0, cb: 5, ab: 5, epb: true, spb: false, ib: 2, ib2: 0 },
];

fn subset_of(ns: usize, part: usize, i: usize) -> usize {
    match ns { 1 => 0, 2 => ((P2[part] >> i) & 1) as usize, _ => P3[part][i] as usize }
}
fn is_anchor(ns: usize, part: usize, i: usize) -> bool {
    i == 0 || match ns { 2 => A2[part] as usize == i, 3 => A3B[part] as usize == i || A3C[part] as usize == i, _ => false }
}

struct BitR<'a> { d: &'a [u8], pos: u32 }
impl<'a> BitR<'a> {
    fn get(&mut self, n: u32) -> u32 {
        let mut v = 0;
        for k in 0..n { let p = self.pos + k; v |= (((self.d[(p >> 3) as usize] >> (p & 7)) & 1) as u32) << k; }
        self.pos += n; v
    }
}
fn expand(v: u32, bits: u32) -> u32 { if bits >= 8 { v } else { (v << (8 - bits)) | (v >> (2 * bits - 8)) } }
fn interp(a: u32, b: u32, w: u32) -> u32 { ((64 - w) * a + w * b + 32) >> 6 }

/// decode one 16-byte block into 16 RGBA pixels
pub fn decode_block(b: &[u8]) -> [[u8; 4]; 16] {
    let mut out = [[0u8; 4]; 16];
    let mode = match (0..8).find(|&m| (b[0] >> m) & 1 != 0) { Some(m) => m, None => return out }; // reserved: transparent black
    let md = MODES[mode];
    let mut r = BitR { d: b, pos: mode as u32 + 1 };
    let part = r.get(md.pb) as usize;
    let rot = r.get(md.rb);
    let isb = r.get(md.isb);
    let ns = md.ns;
    let mut ep = [[[0u32; 4]; 2]; 3]; // subset, endpoint, comp
    for c in 0..3 { for s in 0..ns { for e in 0..2 { ep[s][e][c] = r.get(md.cb); } } }
    if md.ab > 0 { for s in 0..ns { for e in 0..2 { ep[s][e][3] = r.get(md.ab); } } }
    let (mut cbits, mut abits) = (md.cb, md.ab);
    if md.epb {
        for s in 0..ns { for e in 0..2 { let p = r.get(1); for c in 0..4 { ep[s][e][c] = (ep[s][e][c] << 1) | p; } } }
        cbits += 1; if md.ab > 0 { abits += 1; }
    } else if md.spb {
        for s in 0..ns { let p = r.get(1); for e in 0..2 { for c in 0..4 { ep[s][e][c] = (ep[s][e][c] << 1) | p; } } }
        cbits += 1; if md.ab > 0 { abits += 1; }
    }
    for s in 0..ns { for e in 0..2 {
        for c in 0..3 { ep[s][e][c] = expand(ep[s][e][c], cbits); }
        ep[s][e][3] = if md.ab > 0 { expand(ep[s][e][3], abits) } else { 255 };
    } }
    let mut idx1 = [0u32; 16];
    for i in 0..16 { let n = if is_anchor(ns, part, i) { md.ib - 1 } else { md.ib }; idx1[i] = r.get(n); }
    let mut idx2 = [0u32; 16];
    if md.ib2 > 0 { for i in 0..16 { let n = if i == 0 { md.ib2 - 1 } else { md.ib2 }; idx2[i] = r.get(n); } }
    for i in 0..16 {
        let s = subset_of(ns, part, i);
        let (ci, cbw, ai, abw) = if md.ib2 == 0 { (idx1[i], md.ib, idx1[i], md.ib) }
            else if isb == 0 { (idx1[i], md.ib, idx2[i], md.ib2) } else { (idx2[i], md.ib2, idx1[i], md.ib) };
        let wc = weights(cbw)[ci as usize]; let wa = weights(abw)[ai as usize];
        let mut px = [0u8; 4];
        for c in 0..3 { px[c] = interp(ep[s][0][c], ep[s][1][c], wc) as u8; }
        px[3] = interp(ep[s][0][3], ep[s][1][3], wa) as u8;
        match rot { 1 => px.swap(0, 3), 2 => px.swap(1, 3), 3 => px.swap(2, 3), _ => {} }
        out[i] = px;
    }
    out
}
