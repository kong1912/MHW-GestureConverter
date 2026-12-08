//! one MMD motion -> the hunter gesture tracks (body bones, root, the game's IK helper bones 247-254, face channel 251)
use crate::lmt::Out;
use crate::math::*;
use crate::retarget::{Bound, HPose, Hunter, Mmd};
use crate::vmd;

pub struct Conv { pub frames: u32, pub tracks: Vec<Out>, pub poses: Vec<HPose>, pub notes: Vec<String> }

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
pub fn convert(v: &vmd::Vmd, m: &Mmd, h: &Hunter, first: u32, last: u32, recentre: bool, face_vmd: Option<&vmd::Vmd>) -> Conv {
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
    let n = poses.len();
    let ix = |id: i32| h.index_of(id);
    let mut tracks = vec![];
    // body: every hunter bone that has an MMD bone, in skeleton order
    tracks.push(Out::Rot(0, vec![QI; n]));
    tracks.push(Out::Pos(0, poses.iter().map(|p| p.root).collect()));
    let mut ids: Vec<(i32, usize)> = h.sk.iter().enumerate().filter(|(i, _)| h.map[*i].is_some()).map(|(i, b)| (b.id, i)).collect();
    ids.sort();
    for (id, i) in ids { let mut q: Vec<Q> = poses.iter().map(|p| p.lr[i]).collect(); cont(&mut q); tracks.push(Out::Rot(id, q)); }
    let missing: Vec<&str> = crate::retarget::BONE_MAP.iter().filter(|(id, nm)| !m.idx.contains_key(*nm) && ix(*id).is_some()).map(|x| x.1).collect();
    if missing.iter().any(|x| x.contains("足先EX")) { notes.push("toes stay still (the MMD skeleton has no toe bones)".into()); }
    let other: Vec<&str> = missing.iter().copied().filter(|x| !x.contains("足先EX")).collect();
    if !other.is_empty() { notes.push(format!("not in the MMD skeleton, stays still: {}", other.join(", "))); }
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
    let fv = face_vmd.unwrap_or(v);
    let ev = crate::faces::choreo(fv, first, last);
    if ev.is_empty() { notes.push("no face keys: neutral face".into()); } else { notes.push(format!("{} face changes", ev.len())); }
    tracks.push(Out::PosKeys(251, crate::faces::keys(&ev, 2 * (n as u32 - 1))));
    let mut q: Vec<Q> = poses.iter().map(|p| p.wr[hd]).collect(); cont(&mut q);
    tracks.push(Out::Rot(252, q));
    tracks.push(Out::Pos(252, poses.iter().map(|p| add(p.wp[hd], p.wr[hd].rot([0.0, 1.0, -3.5]))).collect()));
    tracks.push(Out::Rot(253, vec![QI; n]));
    tracks.push(Out::Pos(253, vec![[0.0; 3]; n]));
    let mut q: Vec<Q> = poses.iter().map(|p| p.lr[hd]).collect(); cont(&mut q);
    tracks.push(Out::Rot(254, q));
    Conv { frames: 2 * (n as u32 - 1), tracks, poses, notes }
}
