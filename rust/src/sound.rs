//! Gesture sounds. Chain heard in game (Wwise Vorbis, PCM and ADPCM all play):
//! gesture TIML EventLoop (type 0x24006667) ReqNo -> sound/pl/pl_prop_cmn_snd_ev.wwev record (ReqNo -> Wwise event id)
//! -> banks named in sound/pl/pl_prop_cmn_snd_bk.wwbk (we add our bank "pl_gesture_snd")
//! -> pl_gesture_snd.nbnk: Event -> Play action -> Sound (parent = the gesture prop actor-mixer of pl_prop_cmn) + ADPCM wem.
//! An EventLoop sound is held while its mFlag bit is on, so the game stops it when the gesture ends or is cancelled.
//! ReqNo for a gesture's sounds: 10000 + (file*1000 + entry)*5 + k, k = 0..4 (EventLoop slots E, G, H, D, C).

use std::collections::BTreeMap;

pub const BANK: &str = "pl_gesture_snd";
pub const WWEV_PATH: &str = "nativePC/sound/pl/pl_prop_cmn_snd_ev.wwev";
pub const WWBK_PATH: &str = "nativePC/sound/pl/pl_prop_cmn_snd_bk.wwbk";
pub const BANK_PATH: &str = "nativePC/sound/wwise/Windows/pl_gesture_snd.nbnk";
pub const MAX_SOUNDS: usize = 5;
/// the game's own event and bank lists (built in)
fn van_wwev() -> &'static [u8] { crate::gamedata::get().wwev }
fn van_wwbk() -> &'static [u8] { crate::gamedata::get().wwbk }
/// pl_prop_cmn's bank header (Wwise 2016.2, bank version 120); the bank id is replaced
const BKHD: [u8; 28] = [0x78, 0, 0, 0, 0xe8, 0x08, 0x4f, 0xf9, 0, 0, 0, 0, 0, 0, 0, 0, 0x5a, 0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/// a Ninja Star prop sound of pl_prop_cmn (id 97364334): codec, source id, size and parent are replaced
const SOUND: [u8; 42] = [0x01, 0x00, 0x04, 0x00, 0x00, 0xe8, 0x73, 0xe8, 0x31, 0x79, 0x12, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xc3, 0xdf, 0xa4, 0x11, 0x00, 0x00, 0x00, 0xc0, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
/// 2026-12-12: our sounds no longer sit under the gesture prop actor-mixer 1004393763: that mixer has a pitch
/// randomizer (-50..+50 cents), so every play of a dance song ran up to ~3 % faster or slower (Kong heard it per loop).
/// Now the sound hangs from that mixer's own parent (pl_prop_cmn root 694534885, no randomizer) and carries the
/// mixer's other settings itself: output bus 734376344, volume -9 dB, prop 14 = 100, 3D positioning with attenuation 0x20BCD78A.
const PARENT_ROOT: u32 = 694534885;
const BUS: u32 = 734376344;
const ATTEN: u32 = 0x20BC_D78A;
const ADPCM: u32 = 0x0002_0001;

pub fn fnv(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for c in s.to_lowercase().bytes() { h = h.wrapping_mul(16777619); h ^= c as u32; }
    h
}
fn ev_id(req: u16) -> u32 { fnv(&format!("gsnd_ev_{}", req)) }
fn act_id(req: u16) -> u32 { fnv(&format!("gsnd_act_{}", req)) }
fn snd_id(req: u16) -> u32 { fnv(&format!("gsnd_snd_{}", req)) }
fn media_id(req: u16) -> u32 { fnv(&format!("gsnd_media_{}", req)) }
pub fn req_base(file: usize, entry: usize) -> u16 { (10000 + (file * 1000 + entry) * 5) as u16 }

// ------------------------------------------------------------------ audio in

/// decoded audio: interleaved 16-bit, 1 or 2 channels
#[derive(Clone)]
pub struct Clip { pub name: String, pub ch: usize, pub rate: u32, pub pcm: Vec<i16> }
impl Clip {
    pub fn secs(&self) -> f64 { self.pcm.len() as f64 / (self.ch.max(1) as f64 * self.rate.max(1) as f64) }
}

fn wav(d: &[u8]) -> Result<(usize, u32, Vec<i16>), String> {
    if d.len() < 12 || &d[0..4] != b"RIFF" || &d[8..12] != b"WAVE" { return Err("not a .wav file".into()); }
    let (mut fmt, mut data) = (None, None);
    let mut i = 12;
    while i + 8 <= d.len() {
        let n = u32::from_le_bytes(d[i + 4..i + 8].try_into().unwrap()) as usize;
        let body = &d[i + 8..(i + 8 + n).min(d.len())];
        match &d[i..i + 4] { b"fmt " => fmt = Some(body), b"data" => data = Some(body), _ => {} }
        i += 8 + n + (n & 1);
    }
    let (f, data) = (fmt.ok_or("wav has no fmt")?, data.ok_or("wav has no data")?);
    if f.len() < 16 { return Err("bad wav fmt".into()); }
    let u16_ = |o: usize| u16::from_le_bytes([f[o], f[o + 1]]);
    let mut tag = u16_(0); let ch = u16_(2) as usize; let rate = u32::from_le_bytes(f[4..8].try_into().unwrap()); let bits = u16_(14);
    if tag == 0xFFFE && f.len() >= 26 { tag = u16_(24); }
    if ch == 0 { return Err("wav has no channels".into()); }
    let s: Vec<f32> = match (tag, bits) {
        (1, 8) => data.iter().map(|&b| (b as f32 - 128.0) / 128.0).collect(),
        (1, 16) => data.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect(),
        (1, 24) => data.chunks_exact(3).map(|b| (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8388608.0).collect(),
        (1, 32) => data.chunks_exact(4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32 / 2147483648.0).collect(),
        (3, 32) => data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect(),
        _ => return Err(format!("this .wav type is not supported (format {}, {} bit)", tag, bits)),
    };
    // keep 1 or 2 channels (more are mixed to stereo by taking the first two)
    let frames = s.len() / ch;
    let och = ch.min(2);
    let mut out = Vec::with_capacity(frames * och);
    for fr in 0..frames { for c in 0..och { out.push((s[fr * ch + c].clamp(-1.0, 1.0) * 32767.0) as i16); } }
    Ok((och, rate, out))
}

/// .wav read directly; mp3 / ogg / flac / m4a ... through ffmpeg if it is installed
pub fn load(path: &std::path::Path) -> Result<Clip, String> {
    let name = path.file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
    let is_wav = path.extension().map(|x| x.eq_ignore_ascii_case("wav")).unwrap_or(false);
    let (ch, rate, pcm) = if is_wav { wav(&std::fs::read(path).map_err(|e| e.to_string())?)? } else {
        let mut cmd = std::process::Command::new("ffmpeg");
        cmd.args(["-v", "error", "-i"]).arg(path).args(["-f", "s16le", "-ac", "2", "-ar", "48000", "-"]);
        #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
        let o = cmd.output().map_err(|_| "only .wav files can be read (install ffmpeg to use mp3, ogg, flac ...)".to_string())?;
        if !o.status.success() || o.stdout.is_empty() { return Err(format!("ffmpeg could not read it: {}", String::from_utf8_lossy(&o.stderr).trim())); }
        (2, 48000, o.stdout.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect())
    };
    if pcm.is_empty() { return Err("the sound is empty".into()); }
    Ok(Clip { name, ch, rate, pcm })
}

// ------------------------------------------------------------------ Wwise ADPCM

const STEP: [i32; 89] = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];
const IDX: [i32; 8] = [-1, -1, -1, -1, 2, 4, 6, 8];
fn ima_step(hist: i32, si: i32, nib: u8) -> (i32, i32) {
    let st = STEP[si as usize];
    let mut diff = ((2 * (nib & 7) as i32 + 1) * st) >> 3;
    if nib & 8 != 0 { diff = -diff; }
    ((hist + diff).clamp(-32768, 32767), (si + IDX[(nib & 7) as usize]).clamp(0, 88))
}
/// Wwise ADPCM (what Wwise 2016 writes for "ADPCM"): per channel 0x24-byte blocks of 64 samples =
/// i16 first sample + u8 step index + pad, then 63 nibbles (low nibble first); stereo = the channels' blocks one after another
pub fn adpcm_wem(c: &Clip) -> Vec<u8> {
    let ch = c.ch;
    let frames = c.pcm.len() / ch;
    let blocks = (frames + 63) / 64;
    let mut data = Vec::with_capacity(blocks * 0x24 * ch);
    let mut si = vec![0i32; ch];
    for b in 0..blocks {
        for k in 0..ch {
            let smp = |i: usize| -> i32 { let f = b * 64 + i; if f < frames { c.pcm[f * ch + k] as i32 } else { 0 } };
            let mut blk = [0u8; 0x24];
            let mut hist = smp(0);
            blk[0..2].copy_from_slice(&(hist as i16).to_le_bytes()); blk[2] = si[k] as u8;
            for i in 1..64 {
                let want = smp(i);
                // best nibble for this sample
                let mut best = (0u8, i64::MAX, hist, si[k]);
                for nib in 0..16u8 {
                    let (h, s) = ima_step(hist, si[k], nib);
                    let e = ((h - want) as i64).pow(2);
                    if e < best.1 { best = (nib, e, h, s); }
                }
                let j = i - 1;
                blk[4 + j / 2] |= if j & 1 == 0 { best.0 } else { best.0 << 4 };
                hist = best.2; si[k] = best.3;
            }
            data.extend_from_slice(&blk);
        }
    }
    let layout: u32 = if ch == 1 { 0x4101 } else { 0x3102 };
    let mut fmt = vec![];
    fmt.extend_from_slice(&2u16.to_le_bytes()); fmt.extend_from_slice(&(ch as u16).to_le_bytes()); fmt.extend_from_slice(&c.rate.to_le_bytes());
    fmt.extend_from_slice(&((c.rate as u64 * 0x24 * ch as u64 / 64) as u32).to_le_bytes()); fmt.extend_from_slice(&((0x24 * ch) as u16).to_le_bytes());
    fmt.extend_from_slice(&4u16.to_le_bytes()); fmt.extend_from_slice(&6u16.to_le_bytes()); fmt.extend_from_slice(&0u16.to_le_bytes()); fmt.extend_from_slice(&layout.to_le_bytes());
    let mut w = b"RIFF".to_vec();
    w.extend_from_slice(&((4 + 8 + fmt.len() + 8 + 4 + 8 + data.len()) as u32).to_le_bytes()); w.extend_from_slice(b"WAVE");
    w.extend_from_slice(b"fmt "); w.extend_from_slice(&(fmt.len() as u32).to_le_bytes()); w.extend_from_slice(&fmt);
    w.extend_from_slice(b"JUNK"); w.extend_from_slice(&4u32.to_le_bytes()); w.extend_from_slice(&[0; 4]);
    w.extend_from_slice(b"data"); w.extend_from_slice(&(data.len() as u32).to_le_bytes()); w.extend_from_slice(&data);
    w
}

// ------------------------------------------------------------------ bank, event list, bank list

fn chunks(d: &[u8]) -> BTreeMap<[u8; 4], (usize, usize)> {
    let mut c = BTreeMap::new(); let mut i = 0;
    while i + 8 <= d.len() { let n = u32::from_le_bytes(d[i + 4..i + 8].try_into().unwrap()) as usize; c.insert(d[i..i + 4].try_into().unwrap(), (i + 8, n)); i += 8 + n; }
    c
}
/// the sounds (ReqNo, wem) in one of our banks
pub fn read_bank(d: &[u8]) -> Vec<(u16, Vec<u8>)> {
    let c = chunks(d);
    let (Some(&(di, dn)), Some(&(ds, _))) = (c.get(b"DIDX"), c.get(b"DATA")) else { return vec![] };
    let mut media = BTreeMap::new();
    if di.checked_add(dn).map_or(true, |e| e > d.len()) { return vec![]; }
    for k in 0..dn / 12 { let r = |o: usize| u32::from_le_bytes(d[di + 12 * k + o..di + 12 * k + o + 4].try_into().unwrap()); media.insert(r(0), (r(4) as usize, r(8) as usize)); }
    let mut out = vec![];
    for req in 10000u16..=30000 {
        if let Some(&(o, n)) = media.get(&media_id(req)) { if ds.checked_add(o).and_then(|x| x.checked_add(n)).map_or(false, |e| e <= d.len()) { out.push((req, d[ds + o..ds + o + n].to_vec())); } }
    }
    out
}
pub fn bank(sounds: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let id = fnv(BANK);
    let mut bk = BKHD; bk[4..8].copy_from_slice(&id.to_le_bytes());
    let (mut didx, mut data, mut hirc) = (vec![], vec![], vec![]);
    let obj = |h: &mut Vec<u8>, tp: u8, oid: u32, body: &[u8]| { h.push(tp); h.extend_from_slice(&((body.len() + 4) as u32).to_le_bytes()); h.extend_from_slice(&oid.to_le_bytes()); h.extend_from_slice(body); };
    for (req, wem) in sounds {
        while data.len() % 16 != 0 { data.push(0); }
        didx.extend_from_slice(&media_id(*req).to_le_bytes()); didx.extend_from_slice(&(data.len() as u32).to_le_bytes()); didx.extend_from_slice(&(wem.len() as u32).to_le_bytes());
        data.extend_from_slice(wem);
        let codec = if wem.len() > 22 && u16::from_le_bytes([wem[20], wem[21]]) == 2 { ADPCM } else { 0x0004_0001 };
        let mut s = codec.to_le_bytes().to_vec(); s.push(0);
        s.extend_from_slice(&media_id(*req).to_le_bytes()); s.extend_from_slice(&(wem.len() as u32).to_le_bytes()); s.push(SOUND[13]);
        s.extend_from_slice(&SOUND[14..17]); s.extend_from_slice(&BUS.to_le_bytes()); s.extend_from_slice(&PARENT_ROOT.to_le_bytes());
        s.push(0);                                                    // priority bits
        s.extend_from_slice(&[2, 0x00, 0x0e]); s.extend_from_slice(&(-9.0f32).to_le_bytes()); s.extend_from_slice(&100.0f32.to_le_bytes());
        s.push(0);                                                    // no randomizers
        s.extend_from_slice(&[0xd9, 0x01]); s.extend_from_slice(&ATTEN.to_le_bytes()); s.push(0x02);   // positioning + aux as the mixer
        s.extend_from_slice(&SOUND[30..42]);                          // advanced settings / states / rtpc of the Ninja Star sound
        obj(&mut hirc, 2, snd_id(*req), &s);
        let mut a = vec![0x03, 0x04]; a.extend_from_slice(&snd_id(*req).to_le_bytes()); a.extend_from_slice(&[0, 0, 0, 4]); a.extend_from_slice(&id.to_le_bytes());
        obj(&mut hirc, 3, act_id(*req), &a);
        let mut e = 1u32.to_le_bytes().to_vec(); e.extend_from_slice(&act_id(*req).to_le_bytes());
        obj(&mut hirc, 4, ev_id(*req), &e);
    }
    let mut out = vec![];
    let mut put = |t: &[u8], b: &[u8]| { out.extend_from_slice(t); out.extend_from_slice(&(b.len() as u32).to_le_bytes()); out.extend_from_slice(b); };
    put(b"BKHD", &bk);
    put(b"DIDX", &didx); put(b"DATA", &data);
    let mut h = (sounds.len() as u32 * 3).to_le_bytes().to_vec(); h.extend_from_slice(&hirc);
    put(b"HIRC", &h);
    out
}

const REC: usize = 129;
fn wwev_records(d: &[u8]) -> Option<(usize, usize)> {
    if d.len() < 16 || &d[0..4] != b"WWEV" { return None; }
    let n = u32::from_le_bytes(d[8..12].try_into().unwrap()) as usize;
    let st = d.len().checked_sub(REC * n)?;
    Some((st, n))
}
/// event list: drop the records `drop` says, add one record per ReqNo (copied from the Ninja Star throw sound's record)
pub fn wwev(base: &[u8], drop: impl Fn(u16) -> bool, add: &[u16]) -> Result<Vec<u8>, String> {
    let (st, n) = wwev_records(base).ok_or("the player sound event list (.wwev) is not readable")?;
    let (vs, vn) = wwev_records(van_wwev()).unwrap();
    let tmpl = (0..vn).map(|i| &van_wwev()[vs + REC * i..vs + REC * (i + 1)]).find(|r| u16::from_le_bytes([r[0], r[1]]) == 573).ok_or("no template record")?;
    let mut out = base[..st].to_vec();
    let mut cnt = 0u32;
    for i in 0..n { let r = &base[st + REC * i..st + REC * (i + 1)]; if !drop(u16::from_le_bytes([r[0], r[1]])) { out.extend_from_slice(r); cnt += 1; } }
    for &req in add { let mut r = tmpl.to_vec(); r[0..2].copy_from_slice(&req.to_le_bytes()); r[4..8].copy_from_slice(&ev_id(req).to_le_bytes()); out.extend_from_slice(&r); cnt += 1; }
    out[8..12].copy_from_slice(&cnt.to_le_bytes());
    Ok(out)
}
/// bank list with our bank added (once)
pub fn wwbk(base: &[u8]) -> Vec<u8> {
    let name = format!("{}\0", BANK);
    if base.windows(name.len()).any(|w| w == name.as_bytes()) || base.len() < 12 { return base.to_vec(); }
    let mut out = base.to_vec();
    let n = u32::from_le_bytes(out[8..12].try_into().unwrap()) + 1; out[8..12].copy_from_slice(&n.to_le_bytes());
    out.extend_from_slice(BANK.as_bytes()); out.extend_from_slice(&[0, 0, 0]);
    out
}

/// the three sound files for a pack: `old` = the pack's files (path lowercase -> data), `slot_reqs` = this gesture's ReqNo range
/// (its old sounds are replaced by `new`). None when the pack ends up with no sounds and had none.
pub fn pack_files(old: &BTreeMap<String, Vec<u8>>, slot_req: u16, new: &[(u16, Vec<u8>)]) -> Result<Option<Vec<(String, Vec<u8>)>>, String> {
    let get = |p: &str| old.get(&p.to_lowercase()).cloned();
    let old_bank = get(BANK_PATH);
    if old_bank.is_none() && new.is_empty() { return Ok(None); }
    let mine = |r: u16| r >= slot_req && r < slot_req + MAX_SOUNDS as u16;
    let mut sounds: Vec<(u16, Vec<u8>)> = old_bank.as_deref().map(read_bank).unwrap_or_default().into_iter().filter(|s| !mine(s.0)).collect();
    sounds.extend(new.iter().cloned());
    sounds.sort_by_key(|s| s.0);
    let ev_base = get(WWEV_PATH).unwrap_or_else(|| van_wwev().to_vec());
    let reqs: Vec<u16> = sounds.iter().map(|s| s.0).collect();
    // drop every record of ours (old ones of this gesture and the others, re-added below) so nothing is doubled
    let ev = wwev(&ev_base, |r| r >= 10000, &reqs)?;
    let bk = wwbk(&get(WWBK_PATH).unwrap_or_else(|| van_wwbk().to_vec()));
    Ok(Some(vec![(WWEV_PATH.into(), ev), (WWBK_PATH.into(), bk), (BANK_PATH.into(), bank(&sounds))]))
}

impl Clip {
    /// loudness envelope for drawing: the peak of every 1/100 s, 0-255
    pub fn peaks(&self) -> Vec<u8> {
        let ch = self.ch.max(1); let per = (self.rate as usize / 100).max(1) * ch;
        self.pcm.chunks(per).map(|b| (b.iter().map(|v| (*v as i32).unsigned_abs()).max().unwrap_or(0) >> 7).min(255) as u8).collect()
    }
    /// the same sound louder or quieter (1.0 = as it is)
    pub fn with_volume(&self, vol: f32) -> Clip {
        if (vol - 1.0).abs() < 1e-3 { return self.clone(); }
        Clip { name: self.name.clone(), ch: self.ch, rate: self.rate, pcm: self.pcm.iter().map(|v| (*v as f32 * vol).clamp(-32768.0, 32767.0) as i16).collect() }
    }
    /// fade in over the first `fi` seconds and out over the last `fo` seconds
    pub fn with_fades(&self, fi: f64, fo: f64) -> Clip {
        if fi <= 0.0 && fo <= 0.0 { return self.clone(); }
        let ch = self.ch.max(1); let n = self.pcm.len() / ch;
        let (a, b) = ((fi * self.rate as f64) as usize, (fo * self.rate as f64) as usize);
        let pcm = self.pcm.iter().enumerate().map(|(j, v)| {
            let i = j / ch;
            let mut g = 1.0f64;
            if a > 0 && i < a { g = i as f64 / a as f64; }
            if b > 0 && i + b > n { g = g.min((n - i) as f64 / b as f64); }
            (*v as f64 * g) as i16
        }).collect();
        Clip { name: self.name.clone(), ch: self.ch, rate: self.rate, pcm }
    }
    /// only the first `secs` seconds of the sound
    pub fn cut_back(&self, secs: f64) -> Clip {
        let ch = self.ch.max(1); let k = ((secs.max(0.0) * self.rate as f64) as usize * ch).min(self.pcm.len());
        Clip { name: self.name.clone(), ch: self.ch, rate: self.rate, pcm: self.pcm[..k].to_vec() }
    }
    /// the sound without its first `secs` seconds
    pub fn cut_front(&self, secs: f64) -> Clip {
        let ch = self.ch.max(1); let k = ((secs.max(0.0) * self.rate as f64) as usize * ch).min(self.pcm.len());
        Clip { name: self.name.clone(), ch: self.ch, rate: self.rate, pcm: self.pcm[k..].to_vec() }
    }
}

/// 16-bit stereo 48 kHz samples as a .wav file (for the preview video)
pub fn write_wav(path: &std::path::Path, pcm: &[i16]) -> std::io::Result<()> {
    let n = (pcm.len() * 2) as u32;
    let mut d = Vec::with_capacity(44 + n as usize);
    d.extend_from_slice(b"RIFF"); d.extend_from_slice(&(36 + n).to_le_bytes()); d.extend_from_slice(b"WAVEfmt ");
    d.extend_from_slice(&16u32.to_le_bytes()); d.extend_from_slice(&1u16.to_le_bytes()); d.extend_from_slice(&2u16.to_le_bytes());
    d.extend_from_slice(&48000u32.to_le_bytes()); d.extend_from_slice(&(48000u32 * 4).to_le_bytes()); d.extend_from_slice(&4u16.to_le_bytes()); d.extend_from_slice(&16u16.to_le_bytes());
    d.extend_from_slice(b"data"); d.extend_from_slice(&n.to_le_bytes());
    for v in pcm { d.extend_from_slice(&v.to_le_bytes()); }
    std::fs::write(path, d)
}

/// Mix the gesture's sounds into 48 kHz stereo, from game frame `from` to `to` (60 fps), for hearing them in the app.
pub fn mix(sounds: &[(&Clip, u32, f32)], from: f64, to: f64) -> Vec<i16> {
    const SR: f64 = 48000.0;
    let n = (((to - from).max(0.0) / 60.0) * SR) as usize;
    let mut acc = vec![0i32; n * 2];
    for &(c, f0, vol) in sounds {
        let f0 = &f0; let vol = vol as f64;
        let ch = c.ch.max(1); let frames = c.pcm.len() / ch; if frames == 0 { continue; }
        let off = (*f0 as f64 - from) / 60.0; // seconds from mix start to the clip start
        let i0 = ((off * SR).ceil().max(0.0)) as usize;
        let i1 = (((off + c.secs()) * SR).floor().max(0.0) as usize).min(n);
        let step = c.rate as f64 / SR;
        for i in i0..i1 {
            let s = ((i as f64 / SR - off) * c.rate as f64).max(0.0);
            let k = (s as usize).min(frames - 1); let _ = step;
            let l = c.pcm[k * ch] as i32; let r = if ch > 1 { c.pcm[k * ch + 1] as i32 } else { l };
            acc[i * 2] += (l as f64 * vol) as i32; acc[i * 2 + 1] += (r as f64 * vol) as i32;
        }
    }
    acc.into_iter().map(|v| v.clamp(-32768, 32767) as i16).collect()
}

/// Plays one 48 kHz stereo buffer on the default output (Windows waveOut). Dropping it stops the sound.
pub struct Out { h: usize, hdr: Box<WaveHdr>, _buf: Vec<i16> }
#[repr(C, packed)] struct WaveFmt { tag: u16, ch: u16, rate: u32, bps: u32, align: u16, bits: u16, cb: u16 }
#[repr(C)] struct WaveHdr { data: *mut u8, len: u32, rec: u32, user: usize, flags: u32, loops: u32, next: *mut WaveHdr, res: usize }
#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" { fn LoadLibraryA(n: *const u8) -> usize; fn GetProcAddress(m: usize, n: *const u8) -> usize; }
/// winmm waveOut functions, loaded at run time (no import library needed)
#[cfg(windows)]
struct Wmm { open: unsafe extern "system" fn(*mut usize, u32, *const WaveFmt, usize, usize, u32) -> u32, prep: unsafe extern "system" fn(usize, *mut WaveHdr, u32) -> u32,
    unprep: unsafe extern "system" fn(usize, *mut WaveHdr, u32) -> u32, write: unsafe extern "system" fn(usize, *mut WaveHdr, u32) -> u32, reset: unsafe extern "system" fn(usize) -> u32, close: unsafe extern "system" fn(usize) -> u32 }
#[cfg(windows)]
fn wmm() -> Option<&'static Wmm> {
    static W: std::sync::OnceLock<Option<Wmm>> = std::sync::OnceLock::new();
    W.get_or_init(|| unsafe {
        let m = LoadLibraryA(b"winmm.dll\0".as_ptr()); if m == 0 { return None; }
        let g = |n: &[u8]| { let p = GetProcAddress(m, n.as_ptr()); if p == 0 { None } else { Some(p) } };
        Some(Wmm { open: std::mem::transmute(g(b"waveOutOpen\0")?), prep: std::mem::transmute(g(b"waveOutPrepareHeader\0")?), unprep: std::mem::transmute(g(b"waveOutUnprepareHeader\0")?),
            write: std::mem::transmute(g(b"waveOutWrite\0")?), reset: std::mem::transmute(g(b"waveOutReset\0")?), close: std::mem::transmute(g(b"waveOutClose\0")?) })
    }).as_ref()
}
impl Out {
    #[cfg(windows)]
    pub fn play(mut buf: Vec<i16>) -> Option<Out> {
        if buf.is_empty() { return None; }
        let fmt = WaveFmt { tag: 1, ch: 2, rate: 48000, bps: 48000 * 4, align: 4, bits: 16, cb: 0 };
        let mut h = 0usize;
        let w = wmm()?;
        unsafe {
            if (w.open)(&mut h, 0xFFFF_FFFF, &fmt, 0, 0, 0) != 0 { return None; }
            let mut hdr = Box::new(WaveHdr { data: buf.as_mut_ptr() as *mut u8, len: (buf.len() * 2) as u32, rec: 0, user: 0, flags: 0, loops: 0, next: std::ptr::null_mut(), res: 0 });
            let n = std::mem::size_of::<WaveHdr>() as u32;
            if (w.prep)(h, &mut *hdr, n) != 0 { (w.close)(h); return None; }
            if (w.write)(h, &mut *hdr, n) != 0 { (w.unprep)(h, &mut *hdr, n); (w.close)(h); return None; }
            Some(Out { h, hdr, _buf: buf })
        }
    }
    #[cfg(not(windows))]
    pub fn play(_buf: Vec<i16>) -> Option<Out> { None }
}
impl Drop for Out {
    fn drop(&mut self) {
        #[cfg(windows)]
        // SAFETY: h is the device play() opened and hdr the header it prepared; both are released exactly once here
        if let Some(w) = wmm() { unsafe { (w.reset)(self.h); (w.unprep)(self.h, &mut *self.hdr, std::mem::size_of::<WaveHdr>() as u32); (w.close)(self.h); } }
    }
}
