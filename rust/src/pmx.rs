//! MMD model (.pmx): only the skeleton (bones, IK chains, inherited rotation) is read
use crate::bytes::Rd;
use crate::math::V3;

#[derive(Clone, Debug)]
pub struct IkLink { pub bone: usize, pub limit: Option<(V3, V3)> }
#[derive(Clone, Debug)]
pub struct Ik { pub target: usize, pub loops: u32, pub limit_angle: f64, pub links: Vec<IkLink> }
#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String, pub pos: V3, pub parent: Option<usize>, pub layer: i32, pub flags: u16,
    pub grant: Option<(usize, f64)>, pub grant_rot: bool, pub grant_move: bool, pub ik: Option<Ik>,
}
#[cfg_attr(not(feature = "dev"), allow(dead_code))] // read by the developer commands
pub struct Pmx { pub name: String, pub bones: Vec<Bone>, pub header_end: usize, pub bones_start: usize, pub bones_end: usize }

struct Ctx { utf8: bool, vsize: usize, tsize: usize, msize: usize, bsize: usize }

fn text(r: &mut Rd, c: &Ctx) -> Result<String, String> {
    let n = r.i32()?; if n < 0 { return Err("bad text".into()); }
    let b = r.bytes(n as usize)?;
    Ok(if c.utf8 { String::from_utf8_lossy(b).to_string() } else { String::from_utf16_lossy(&b.chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect::<Vec<_>>()) })
}
fn idx(r: &mut Rd, size: usize) -> Result<i64, String> {
    Ok(match size { 1 => r.i8()? as i64, 2 => r.i16()? as i64, _ => r.i32()? as i64 })
}
fn uidx(r: &mut Rd, size: usize) -> Result<u64, String> { Ok(match size { 1 => r.u8()? as u64, 2 => r.u16()? as u64, _ => r.u32()? as u64 }) }

/// every bone index points at a bone, and walking up the parents always ends at a root
fn check_bones(bones: &[Bone]) -> Result<(), String> {
    let n = bones.len();
    let bad = |j: usize| j >= n;
    for (i, b) in bones.iter().enumerate() {
        if b.parent.map_or(false, bad) || b.grant.map_or(false, |g| bad(g.0))
            || b.ik.as_ref().map_or(false, |k| bad(k.target) || k.links.iter().any(|l| bad(l.bone))) {
            return Err(format!("damaged .pmx: bone {} ({}) points at a bone that does not exist", i, b.name));
        }
        let (mut c, mut steps) = (i, 0);
        while let Some(p) = bones[c].parent { c = p; steps += 1; if steps > n { return Err(format!("damaged .pmx: bone {} ({}) is its own parent", i, b.name)); } }
    }
    Ok(())
}

pub fn read(d: &[u8]) -> Result<Pmx, String> {
    let mut r = Rd::new(d);
    if r.bytes(4)? != b"PMX " { return Err("not an MMD model (.pmx) file".into()); }
    let _ver = r.f32()?;
    let ng = r.u8()? as usize; let g = r.bytes(ng)?;
    if ng < 6 { return Err("damaged .pmx header".into()); }
    let c = Ctx { utf8: g[0] == 1, vsize: g[2] as usize, tsize: g[3] as usize, msize: g[4] as usize, bsize: g[5] as usize };
    let add_uv = g[1] as usize;
    let name = text(&mut r, &c)?; text(&mut r, &c)?; text(&mut r, &c)?; text(&mut r, &c)?;
    let header_end = r.p;
    let nv = r.i32()?;
    for _ in 0..nv {
        r.skip(32 + 16 * add_uv)?;
        match r.u8()? {
            0 => { idx(&mut r, c.bsize)?; }
            1 => { idx(&mut r, c.bsize)?; idx(&mut r, c.bsize)?; r.skip(4)?; }
            2 | 4 => { for _ in 0..4 { idx(&mut r, c.bsize)?; } r.skip(16)?; }
            3 => { idx(&mut r, c.bsize)?; idx(&mut r, c.bsize)?; r.skip(4 + 36)?; }
            t => return Err(format!("unknown vertex weight type {}", t)),
        }
        r.skip(4)?;
    }
    let nf = r.i32()?; for _ in 0..nf { uidx(&mut r, c.vsize)?; }
    let nt = r.i32()?; for _ in 0..nt { text(&mut r, &c)?; }
    let nm = r.i32()?;
    for _ in 0..nm {
        text(&mut r, &c)?; text(&mut r, &c)?; r.skip(16 + 12 + 4 + 12 + 1 + 16 + 4)?;
        idx(&mut r, c.tsize)?; idx(&mut r, c.tsize)?; r.skip(1)?;
        let toon = r.u8()?; if toon == 0 { idx(&mut r, c.tsize)?; } else { r.skip(1)?; }
        text(&mut r, &c)?; r.skip(4)?;
    }
    let _ = c.msize;
    let bones_start = r.p;
    let nb = r.i32()? as usize;
    let mut bones = vec![];
    for _ in 0..nb {
        let name = text(&mut r, &c)?; text(&mut r, &c)?;
        let pos = r.v3()?;
        let p = idx(&mut r, c.bsize)?;
        let layer = r.i32()?;
        let flags = r.u16()?;
        if flags & 0x1 != 0 { idx(&mut r, c.bsize)?; } else { r.skip(12)?; }
        let mut grant = None;
        if flags & 0x300 != 0 { let gp = idx(&mut r, c.bsize)?; let k = r.f32()? as f64; if gp >= 0 { grant = Some((gp as usize, k)); } }
        if flags & 0x400 != 0 { r.skip(12)?; }
        if flags & 0x800 != 0 { r.skip(24)?; }
        if flags & 0x2000 != 0 { r.skip(4)?; }
        let mut ik = None;
        if flags & 0x20 != 0 {
            let target = idx(&mut r, c.bsize)?; let loops = r.i32()?; let limit_angle = r.f32()? as f64;
            let nl = r.i32()?; let mut links = vec![];
            for _ in 0..nl {
                let b = idx(&mut r, c.bsize)?;
                let lim = if r.u8()? != 0 { Some((r.v3()?, r.v3()?)) } else { None };
                links.push(IkLink { bone: b.max(0) as usize, limit: lim });
            }
            ik = Some(Ik { target: target.max(0) as usize, loops: loops.max(0) as u32, limit_angle, links });
        }
        bones.push(Bone { name, pos, parent: if p >= 0 { Some(p as usize) } else { None }, layer, flags, grant, grant_rot: flags & 0x100 != 0, grant_move: flags & 0x200 != 0, ik });
    }
    check_bones(&bones)?;
    Ok(Pmx { name, bones, header_end, bones_start, bones_end: r.p })
}
