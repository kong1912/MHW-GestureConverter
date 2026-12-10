//! one MMD motion -> the hunter gesture tracks (body bones, root, the game's IK helper bones 247-254, face channel 251)
use crate::lmt::Out;
use crate::math::*;
use crate::retarget::{Bound, HPose, Hunter, Mmd};
use crate::vmd;

pub struct Conv { pub frames: u32, pub tracks: Vec<Out>, pub poses: Vec<HPose>, pub notes: Vec<String>, pub faces: Vec<(u32, u32)> }

/// map on all cores, results in order
pub fn par_map<T: Sync, U: Send>(xs: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
    let n = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4).min(16).max(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut slots: Vec<Option<U>> = (0..xs.len()).map(|_| None).collect();
    let res = std::sync::Mutex::new(&mut slots);
    std::thread::scope(|sc| {
        for _ in 0..n {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if i >= xs.len() { break; }
                let u = f(&xs[i]);
                res.lock().unwrap()[i] = Some(u);
            });
        }
    });
    slots.into_iter().map(|x| x.expect("worker died")).collect()
}

fn cont(qs: &mut [Q]) { for i in 1..qs.len() { if qs[i].dot(qs[i - 1]) < 0.0 { qs[i] = qs[i].neg(); } } }

/// faces from the motion's own morph keys (or a separate face .vmd); none = neutral face 125 throughout
#[cfg_attr(not(feature = "dev"), allow(dead_code))]
pub fn convert(v: &vmd::Vmd, m: &Mmd, h: &Hunter, first: u32, last: u32, recentre: bool, face_vmd: Option<&vmd::Vmd>, face_map: &[u32; 10]) -> Conv {
    convert_lift(v, m, h, first, last, recentre, face_vmd, face_map, None)
}

/// the lowest foot under the floor (`floor` = ankle height standing): lift the whole body there, smoothly
/// (2 cm of give, as a rolled or flat foot sits a little lower; no frame moves less than it must; the lift fades in and out over about a quarter second)
fn lift_feet(h: &Hunter, poses: &mut [HPose], floor: f64) -> Option<String> {
    let (ia, ib) = (h.index_of(17)?, h.index_of(21)?);
    let need: Vec<f64> = poses.iter().map(|p| (floor - 2.0 - p.wp[ia][1].min(p.wp[ib][1])).max(0.0)).collect();
    if need.iter().all(|x| *x < 0.5) { return None; }
    let n = need.len(); let w = 8usize;
    let dil: Vec<f64> = (0..n).map(|j| need[j.saturating_sub(w)..(j + w + 1).min(n)].iter().cloned().fold(0.0, f64::max)).collect();
    let up: Vec<f64> = (0..n).map(|j| { let s = &dil[j.saturating_sub(w)..(j + w + 1).min(n)]; s.iter().sum::<f64>() / s.len() as f64 }).collect();
    for (p, &u) in poses.iter_mut().zip(&up) { if u > 0.0 { let d = [0.0, u, 0.0]; p.root = add(p.root, d); for x in &mut p.wp { *x = add(*x, d); } } }
    let big = need.iter().cloned().fold(0.0, f64::max);
    let k = need.iter().filter(|x| **x >= 0.5).count();
    Some(format!("feet kept above the floor: lifted up to {:.0} cm in {}% of the dance", big, (k * 100 / n).max(1)))
}

pub fn convert_lift(v: &vmd::Vmd, m: &Mmd, h: &Hunter, first: u32, last: u32, recentre: bool, face_vmd: Option<&vmd::Vmd>, face_map: &[u32; 10], lift: Option<f64>) -> Conv {
    let bd = Bound::new(m, v);
    let mut notes: Vec<String> = bd.fold_names.iter().map(|x| format!("folded {}", x)).collect();
    let fr: Vec<u32> = (first..=last).collect();
    let mut poses: Vec<HPose> = par_map(&fr, |&f| h.pose(m, &m.pose(&bd, f as f64)));
    if recentre {
        let o = poses[0].root;
        let sh = [o[0], 0.0, o[2]];
        for p in &mut poses { p.root = sub(p.root, sh); for w in &mut p.wp { *w = sub(*w, sh); } }
        if o[0].abs() >= 1.0 || o[2].abs() >= 1.0 { notes.push(format!("start moved to where the hunter stands ({:.0} cm sideways, {:.0} cm forward)", o[0], o[2])); }
    }
    if let Some(fl) = lift { if let Some(nt) = lift_feet(h, &mut poses, fl) { notes.push(nt); } }
    let missing: Vec<&str> = crate::retarget::BONE_MAP.iter().filter(|(id, nm)| !m.idx.contains_key(*nm) && h.index_of(*id).is_some()).map(|x| x.1).collect();
    if missing.iter().any(|x| x.contains("足先EX")) { notes.push("toes stay still (the MMD skeleton has no toe bones)".into()); }
    let other: Vec<&str> = missing.iter().copied().filter(|x| !x.contains("足先EX")).collect();
    if !other.is_empty() { notes.push(format!("not in the MMD skeleton, stays still: {}", other.join(", "))); }
    let fv = face_vmd.unwrap_or(v);
    let ev = crate::faces::choreo_map(fv, first, last, face_map);
    if ev.is_empty() { notes.push("no face keys: neutral face".into()); } else { notes.push(format!("{} face changes", ev.len())); }
    let mut ids: Vec<(i32, usize)> = h.sk.iter().enumerate().filter(|(i, _)| h.map[*i].is_some()).map(|(i, b)| (b.id, i)).collect();
    ids.sort();
    build(h, poses, &ids, &ev, notes)
}

/// gesture tracks from hunter poses: root, the listed body bones, IK helper bones, faces
pub fn build(h: &Hunter, poses: Vec<HPose>, ids: &[(i32, usize)], ev: &[(u32, u32)], notes: Vec<String>) -> Conv {
    let n = poses.len();
    let ix = |id: i32| h.index_of(id);
    let mut tracks = vec![];
    // body: every hunter bone that has an MMD bone, in skeleton order
    tracks.push(Out::Rot(0, vec![QI; n]));
    tracks.push(Out::Pos(0, poses.iter().map(|p| p.root).collect()));
    for &(id, i) in ids { let mut q: Vec<Q> = poses.iter().map(|p| p.lr[i]).collect(); cont(&mut q); tracks.push(Out::Rot(id, q)); }
    // IK helper bones as vanilla gestures carry them
    let (sp, w8, w12, p40, p57, a16, a20, hd) = (ix(2).unwrap(), ix(8).unwrap(), ix(12).unwrap(), ix(40).unwrap(), ix(57).unwrap(), ix(16).unwrap(), ix(20).unwrap(), ix(4).unwrap());
    for (ik, w, pl) in [(247, w12, p57), (248, w8, p40)] {
        let mut q: Vec<Q> = poses.iter().map(|p| p.wr[sp].conj().mul(p.wr[w]).normalize()).collect(); cont(&mut q);
        tracks.push(Out::Rot(ik, q));
        tracks.push(Out::Pos(ik, poses.iter().map(|p| p.wr[sp].conj().rot(sub(p.wp[pl], p.wp[sp]))).collect()));
    }
    for (ik, a) in [(249, a20), (250, a16)] {
        let mut q: Vec<Q> = poses.iter().map(|p| p.wr[a]).collect(); cont(&mut q);
        tracks.push(Out::Rot(ik, q));
        tracks.push(Out::Pos(ik, poses.iter().map(|p| p.wp[a]).collect()));
    }
    tracks.push(Out::Rot(251, vec![QI; n]));
    tracks.push(Out::PosKeys(251, crate::faces::keys(ev, 2 * (n as u32 - 1))));
    let mut q: Vec<Q> = poses.iter().map(|p| p.wr[hd]).collect(); cont(&mut q);
    tracks.push(Out::Rot(252, q));
    tracks.push(Out::Pos(252, poses.iter().map(|p| add(p.wp[hd], p.wr[hd].rot([0.0, 1.0, -3.5]))).collect()));
    tracks.push(Out::Rot(253, vec![QI; n]));
    tracks.push(Out::Pos(253, vec![[0.0; 3]; n]));
    let mut q: Vec<Q> = poses.iter().map(|p| p.lr[hd]).collect(); cont(&mut q);
    tracks.push(Out::Rot(254, q));
    Conv { frames: 2 * (n as u32 - 1), tracks, poses, notes, faces: ev.to_vec() }
}

/// a held pose: one hunter pose kept for `frames` game frames (neutral face)
pub fn still(h: &Hunter, p: &HPose, frames: u32) -> Conv {
    let n = (frames / 2 + 1) as usize;
    let mut ids: Vec<(i32, usize)> = h.sk.iter().enumerate().filter(|(i, _)| h.map[*i].is_some()).map(|(i, b)| (b.id, i)).collect();
    ids.sort();
    let poses: Vec<HPose> = (0..n).map(|_| HPose { lr: p.lr.clone(), root: p.root, wr: p.wr.clone(), wp: p.wp.clone() }).collect();
    build(h, poses, &ids, &[(0, 125)], vec![])
}

/// the dance with its last pose held until game frame `frames` (for sounds that play on after the moves end)
pub fn hold_end(h: &Hunter, c: &Conv, frames: u32) -> Conv {
    let n = (frames / 2 + 1) as usize;
    let cp = |p: &HPose| HPose { lr: p.lr.clone(), root: p.root, wr: p.wr.clone(), wp: p.wp.clone() };
    let mut poses: Vec<HPose> = c.poses.iter().map(cp).collect();
    while poses.len() < n { let l = cp(poses.last().unwrap()); poses.push(l); }
    let mut ids: Vec<(i32, usize)> = h.sk.iter().enumerate().filter(|(i, _)| h.map[*i].is_some()).map(|(i, b)| (b.id, i)).collect();
    ids.sort();
    build(h, poses, &ids, &c.faces, c.notes.clone())
}

/// "which slot is which" pack: list number n = arms raised overhead n / 10 times, then n % 10 claps; repeats
#[cfg_attr(not(feature = "dev"), allow(dead_code))] // read by the developer commands
pub fn finder_clip(h: &Hunter, number: u32) -> Conv {
    let down_l = Q::axis_angle([0.0, 0.0, 1.0], -80f64.to_radians()); let down_r = Q::axis_angle([0.0, 0.0, 1.0], 80f64.to_radians());
    let up_l = Q::axis_angle([0.0, 0.0, 1.0], 75f64.to_radians()); let up_r = Q::axis_angle([0.0, 0.0, 1.0], -75f64.to_radians());
    let open_l = Q::axis_angle([0.0, 1.0, 0.0], -72f64.to_radians()); let open_r = Q::axis_angle([0.0, 1.0, 0.0], 72f64.to_radians());
    let shut_l = Q::axis_angle([0.0, 1.0, 0.0], -106f64.to_radians()); let shut_r = Q::axis_angle([0.0, 1.0, 0.0], 106f64.to_radians());
    // key poses in game frames: (frame, left, right)
    let mut k: Vec<(u32, Q, Q)> = vec![(0, down_l, down_r), (40, down_l, down_r)];
    let mut t = 40;
    for _ in 0..number / 10 { t += 24; k.push((t, up_l, up_r)); t += 16; k.push((t, up_l, up_r)); t += 24; k.push((t, down_l, down_r)); t += 12; k.push((t, down_l, down_r)); }
    if number / 10 > 0 { t += 40; k.push((t, down_l, down_r)); }
    if number % 10 > 0 {
        t += 20; k.push((t, open_l, open_r));
        for _ in 0..number % 10 { t += 14; k.push((t, shut_l, shut_r)); t += 14; k.push((t, open_l, open_r)); }
        t += 20; k.push((t, down_l, down_r));
    }
    t += 90; k.push((t, down_l, down_r));
    let at = |f: u32| -> (Q, Q) {
        let i = k.partition_point(|x| x.0 <= f).max(1);
        if i >= k.len() { let x = k.last().unwrap(); return (x.1, x.2); }
        let (a, b) = (k[i - 1], k[i]);
        let s = (f - a.0) as f64 / (b.0 - a.0) as f64; let s = s * s * (3.0 - 2.0 * s);
        (a.1.slerp(b.1, s), a.2.slerp(b.2, s))
    };
    let poses: Vec<HPose> = (0..=t / 2).map(|j| { let (l, r) = at(2 * j); h.pose_local(&[(6, l), (10, r)], [0.0, 104.0, 0.0]) }).collect();
    let ids: Vec<(i32, usize)> = [6, 10].iter().map(|&id| (id, h.index_of(id).unwrap())).collect();
    build(h, poses, &ids, &[(0, 125)], vec![])
}

/// the game's own animation of one entry, as hunter poses every 2 game frames (for the preview)
pub fn original(h: &Hunter, l: &crate::lmt::Lmt, entry: usize) -> Option<Conv> {
    let e = l.entry(entry).ok()??;
    let rest = h.index_of(0).map(|i| h.sk[i].off).unwrap_or([0.0, 100.0, 0.0]);
    let rots: Vec<&crate::lmt::Track> = e.tracks.iter().filter(|t| t.usage == 0 && t.bone > 0 && t.bone < 150 && !t.keys.is_empty() && h.index_of(t.bone).is_some()).collect();
    let root = e.tracks.iter().find(|t| t.usage == 1 && t.bone == 0 && !t.keys.is_empty());
    let frames = e.frames.max(2);
    let poses: Vec<HPose> = (0..=frames / 2).map(|j| {
        let f = (2 * j) as f64;
        let r: Vec<(i32, Q)> = rots.iter().map(|t| (t.bone, crate::lmt::sample_q(&t.keys, f))).collect();
        h.pose_local(&r, root.map(|t| crate::lmt::sample_v(&t.keys, f)).unwrap_or(rest))
    }).collect();
    Some(Conv { frames: 2 * (poses.len() as u32 - 1), tracks: vec![], poses, notes: vec![], faces: crate::faces::from_entry(&e) })
}

impl Conv {
    /// use these face switches (game frames, face id) in the zip
    pub fn set_faces(&mut self, ev: Vec<(u32, u32)>) {
        let k = crate::faces::keys(&ev, self.frames);
        for t in &mut self.tracks { if let Out::PosKeys(251, x) = t { *x = k.clone(); } }
        self.faces = ev;
    }
}
