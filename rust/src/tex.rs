//! MHW .tex -> RGBA (colour textures only: BC1, BC3, BC7, raw RGBA), for the preview. Picks a mip no bigger than `max`.

pub struct Img { pub w: usize, pub h: usize, pub rgba: Vec<u8> }

fn rgb565(c: u16) -> [u32; 3] {
    let r = ((c >> 11) & 31) as u32; let g = ((c >> 5) & 63) as u32; let b = (c & 31) as u32;
    [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)]
}
fn bc1_block(b: &[u8], px: &mut [[u8; 4]; 16], alpha_ok: bool) {
    let c0 = u16::from_le_bytes([b[0], b[1]]); let c1 = u16::from_le_bytes([b[2], b[3]]);
    let (a, z) = (rgb565(c0), rgb565(c1));
    let mut pal = [[0u8; 4]; 4];
    pal[0] = [a[0] as u8, a[1] as u8, a[2] as u8, 255]; pal[1] = [z[0] as u8, z[1] as u8, z[2] as u8, 255];
    if c0 > c1 || !alpha_ok {
        for k in 0..3 { pal[2][k] = ((2 * a[k] + z[k]) / 3) as u8; pal[3][k] = ((a[k] + 2 * z[k]) / 3) as u8; }
        pal[2][3] = 255; pal[3][3] = 255;
    } else {
        for k in 0..3 { pal[2][k] = ((a[k] + z[k]) / 2) as u8; }
        pal[2][3] = 255; pal[3] = [0, 0, 0, 0];
    }
    let bits = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
    for i in 0..16 { px[i] = pal[((bits >> (2 * i)) & 3) as usize]; }
}
fn bc4_alpha(b: &[u8]) -> [u8; 16] {
    let (a0, a1) = (b[0] as u32, b[1] as u32);
    let mut pal = [0u32; 8]; pal[0] = a0; pal[1] = a1;
    if a0 > a1 { for i in 1..7 { pal[i + 1] = ((7 - i as u32) * a0 + i as u32 * a1) / 7; } }
    else { for i in 1..5 { pal[i + 1] = ((5 - i as u32) * a0 + i as u32 * a1) / 5; } pal[6] = 0; pal[7] = 255; }
    let mut bits = 0u64; for i in 0..6 { bits |= (b[2 + i] as u64) << (8 * i); }
    let mut o = [0u8; 16];
    for i in 0..16 { o[i] = pal[((bits >> (3 * i)) & 7) as usize] as u8; }
    o
}

/// (block bytes, kind) for a tex format: 1 BC1, 3 BC3, 7 BC7, 0 raw RGBA8
fn kind(fmt: u32) -> Option<(usize, u8)> {
    Some(match fmt { 22 | 23 => (8, 1), 24 | 25 => (16, 3), 30 | 31 => (16, 7), 7 | 9 => (4, 0), _ => return None })
}

pub fn decode(d: &[u8], max: usize) -> Option<Img> {
    if d.len() < 0xC0 || &d[0..4] != b"TEX\0" { return None; }
    let u = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
    let (mips, w0, h0, fmt) = (u(0x14) as usize, u(0x18) as usize, u(0x1C) as usize, u(0x24));
    let (bsz, k) = kind(fmt)?;
    if mips == 0 || w0 == 0 || h0 == 0 || mips > 16 || w0 > 16384 || h0 > 16384 { return None; }
    let mut m = 0;
    while m + 1 < mips && ((w0 >> m) > max || (h0 >> m) > max) { m += 1; }
    let (w, h) = ((w0 >> m).max(1), (h0 >> m).max(1));
    let off = u64::from_le_bytes(d.get(0xB8 + 8 * m..0xB8 + 8 * m + 8)?.try_into().ok()?) as usize;
    let mut rgba = vec![0u8; w * h * 4];
    if k == 0 {
        if off.checked_add(w * h * 4)? > d.len() { return None; }
        rgba.copy_from_slice(&d[off..off + w * h * 4]);
        return Some(Img { w, h, rgba });
    }
    let (bw, bh) = ((w + 3) / 4, (h + 3) / 4);
    if off.checked_add(bw * bh * bsz)? > d.len() { return None; }
    for by in 0..bh { for bx in 0..bw {
        let b = &d[off + (by * bw + bx) * bsz..off + (by * bw + bx + 1) * bsz];
        let mut px = [[0u8; 4]; 16];
        match k {
            1 => bc1_block(b, &mut px, true),
            3 => { bc1_block(&b[8..], &mut px, false); let a = bc4_alpha(&b[..8]); for i in 0..16 { px[i][3] = a[i]; } }
            _ => px = crate::bc7::decode_block(b),
        }
        for i in 0..16 {
            let (x, y) = (bx * 4 + i % 4, by * 4 + i / 4);
            if x < w && y < h { rgba[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&px[i]); }
        }
    } }
    Some(Img { w, h, rgba })
}
