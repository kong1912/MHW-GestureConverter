//! Small zip writer (deflate), read back and checked before it is put in place.
fn put16(v: &mut Vec<u8>, x: u16) { v.extend_from_slice(&x.to_le_bytes()); }
fn put32(v: &mut Vec<u8>, x: u32) { v.extend_from_slice(&x.to_le_bytes()); }

pub fn crc32(d: &[u8]) -> u32 {
    let mut t = [0u32; 256];
    for i in 0..256u32 { let mut c = i; for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; } t[i as usize] = c; }
    let mut c = 0xFFFFFFFFu32;
    for &b in d { c = t[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8); }
    c ^ 0xFFFFFFFF
}

pub fn write_zip(path: &std::path::Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    let (dt, dd) = (0u16, ((2026 - 1980) << 9 | 1 << 5 | 1) as u16);
    let mut out = vec![]; let mut cd = vec![];
    let mut packed = vec![];
    for (name, data) in files {
        let comp = miniz_oxide::deflate::compress_to_vec(data, 9);
        let crc = crc32(data);
        let off = out.len() as u32; let nb = name.as_bytes();
        put32(&mut out, 0x04034b50); put16(&mut out, 20); put16(&mut out, 0); put16(&mut out, 8); put16(&mut out, dt); put16(&mut out, dd);
        put32(&mut out, crc); put32(&mut out, comp.len() as u32); put32(&mut out, data.len() as u32); put16(&mut out, nb.len() as u16); put16(&mut out, 0);
        out.extend_from_slice(nb); let doff = out.len(); out.extend_from_slice(&comp);
        put32(&mut cd, 0x02014b50); put16(&mut cd, 20); put16(&mut cd, 20); put16(&mut cd, 0); put16(&mut cd, 8); put16(&mut cd, dt); put16(&mut cd, dd);
        put32(&mut cd, crc); put32(&mut cd, comp.len() as u32); put32(&mut cd, data.len() as u32); put16(&mut cd, nb.len() as u16);
        put16(&mut cd, 0); put16(&mut cd, 0); put16(&mut cd, 0); put16(&mut cd, 0); put32(&mut cd, 0o644 << 16); put32(&mut cd, off);
        cd.extend_from_slice(nb);
        packed.push((doff, comp.len()));
    }
    let (cdo, cds) = (out.len() as u32, cd.len() as u32);
    out.extend_from_slice(&cd);
    put32(&mut out, 0x06054b50); put16(&mut out, 0); put16(&mut out, 0); put16(&mut out, files.len() as u16); put16(&mut out, files.len() as u16);
    put32(&mut out, cds); put32(&mut out, cdo); put16(&mut out, 0);
    // check every file unpacks to the same bytes
    for ((_, data), (o, n)) in files.iter().zip(&packed) {
        let back = miniz_oxide::inflate::decompress_to_vec(&out[*o..*o + *n]).map_err(|_| "zip check failed".to_string())?;
        if &back != data { return Err("zip check failed".into()); }
    }
    let tmp = path.with_extension("zip.part");
    std::fs::write(&tmp, &out).map_err(|e| format!("cannot write {}: {}", tmp.display(), e))?;
    let _ = std::fs::remove_file(path);
    std::fs::rename(&tmp, path).map_err(|e| format!("cannot put the zip in place: {}", e))?;
    Ok(())
}

/// a file name in a zip: UTF-8 when flagged or valid, else Shift-JIS (Japanese zips made without the UTF-8 flag)
fn name_text(b: &[u8], flags: usize) -> String {
    match std::str::from_utf8(b) { Ok(s) => s.to_string(), Err(_) if flags & 0x800 != 0 => String::from_utf8_lossy(b).to_string(), Err(_) => crate::sjis::decode(b) }
}

/// biggest file we unpack from a zip (MHW files are far smaller; this stops zip bombs)
const MAX_FILE: usize = 512 << 20;

/// files of a zip (stored or deflate), by name
pub fn read_zip(d: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let get = |a: usize, n: usize| a.checked_add(n).and_then(|e| d.get(a..e)).ok_or_else(|| "damaged zip".to_string());
    let u16a = |o: usize| get(o, 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let u32a = |o: usize| get(o, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    if d.len() < 22 { return Err("not a zip".into()); }
    let eocd = (d.len().saturating_sub(65_557)..=d.len() - 22).rev().find(|&i| d[i..i + 4] == [0x50, 0x4b, 5, 6]).ok_or("not a zip")?;
    let n = u16a(eocd + 10)?; let mut p = u32a(eocd + 16)?;
    let mut out = vec![];
    for _ in 0..n {
        if u32a(p)? != 0x02014b50 { return Err("damaged zip".into()); }
        let method = u16a(p + 10)?; let cs = u32a(p + 20)?; let us = u32a(p + 24)?;
        let (nl, el, cl) = (u16a(p + 28)?, u16a(p + 30)?, u16a(p + 32)?); let lho = u32a(p + 42)?;
        let name = name_text(get(p + 46, nl)?, u16a(p + 8)?).replace('\u{5c}', "/");
        p += 46 + nl + el + cl;
        if name.ends_with('/') { continue; }
        if us > MAX_FILE { return Err(format!("{} in the zip is too large ({} MB)", name, us >> 20)); }
        let ds = lho + 30 + u16a(lho + 26)? + u16a(lho + 28)?;
        let raw = get(ds, cs)?;
        let data = match method { 0 => Some(raw.to_vec()), 8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, us.max(1)).ok().filter(|x| x.len() == us), _ => None };
        if let Some(x) = data { out.push((name, x)); }
    }
    Ok(out)
}

/// file names in a zip on disk, reading only its end (the central directory)
pub fn names(path: &std::path::Path) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(path) else { return vec![] };
    let Ok(len) = f.seek(SeekFrom::End(0)) else { return vec![] };
    let tail = len.min(65_557) as usize;
    let mut t = vec![0u8; tail];
    if f.seek(SeekFrom::Start(len - tail as u64)).is_err() || f.read_exact(&mut t).is_err() || tail < 22 { return vec![]; }
    let Some(e) = (0..=tail - 22).rev().find(|&i| t[i..i + 4] == [0x50, 0x4b, 5, 6]) else { return vec![] };
    let n = u16::from_le_bytes([t[e + 10], t[e + 11]]) as usize;
    let size = u32::from_le_bytes(t[e + 12..e + 16].try_into().unwrap()) as u64;
    let off = u32::from_le_bytes(t[e + 16..e + 20].try_into().unwrap()) as u64;
    if off + size > len { return vec![]; }
    let mut cd = vec![0u8; size as usize];
    if f.seek(SeekFrom::Start(off)).is_err() || f.read_exact(&mut cd).is_err() { return vec![]; }
    let (mut p, mut out) = (0usize, vec![]);
    for _ in 0..n {
        if p + 46 > cd.len() || cd[p..p + 4] != [0x50, 0x4b, 1, 2] { break; }
        let u = |o: usize| u16::from_le_bytes([cd[p + o], cd[p + o + 1]]) as usize;
        let (nl, el, cl) = (u(28), u(30), u(32));
        if p + 46 + nl > cd.len() { break; }
        out.push(name_text(&cd[p + 46..p + 46 + nl], u(8)).replace('\u{5c}', "/"));
        p += 46 + nl + el + cl;
    }
    out
}
