//! MMD skeleton posing (keys, inherited rotation, CCD IK) and the world-delta retarget onto the MHW hunter skeleton.
//! Method as our Blender script vmd_gesture.py (2026-10-22): arms levelled A -> T, each mapped hunter bone gets the same world
//! rotation change from rest as its MMD bone, hip position scaled to the hunter's hip height. Bone map from Free Kinetics
//! (AsteriskAmpersand, bmaps/mmd_to_mhw_hunter.bmap).
use crate::math::*;
use crate::{pmx, skel, vmd};

/// hunter bone id -> MMD bone name
pub const BONE_MAP: &[(i32, &str)] = &[
    (13, "下半身"), (1, "上半身"), (2, "上半身2"), (3, "首"), (4, "頭"),
    (5, "左肩"), (6, "左腕"), (7, "左ひじ"), (8, "左手首"), (9, "右肩"), (10, "右腕"), (11, "右ひじ"), (12, "右手首"),
    (14, "左足"), (15, "左ひざ"), (16, "左足首"), (17, "左足先EX"), (18, "右足"), (19, "右ひざ"), (20, "右足首"), (21, "右足先EX"),
    (31, "左親指０"), (32, "左親指１"), (33, "左親指２"), (34, "左人指１"), (35, "左人指２"), (36, "左人指３"),
    (37, "左中指１"), (38, "左中指２"), (39, "左中指３"), (41, "左薬指１"), (42, "左薬指２"), (43, "左薬指３"),
    (44, "左小指１"), (45, "左小指２"), (46, "左小指３"),
    (48, "右親指０"), (49, "右親指１"), (50, "右親指２"), (51, "右人指１"), (52, "右人指２"), (53, "右人指３"),
    (54, "右中指１"), (55, "右中指２"), (56, "右中指３"), (58, "右薬指１"), (59, "右薬指２"), (60, "右薬指３"),
    (61, "右小指１"), (62, "右小指２"), (63, "右小指３"),
];
pub const HUNTER_HIP_CM: f64 = 105.0;

pub struct Mmd {
    pub b: Vec<pmx::Bone>,
    order: Vec<usize>,
    iks: Vec<usize>,
    /// per IK bone: bones from the top link down to the target (top-down)
    paths: Vec<Vec<usize>>,
    pub idx: std::collections::HashMap<String, usize>,
    /// T-pose rest world rotation (levelled arms) per bone
    pub trest: Vec<Q>,
}

pub struct Pose { pub wr: Vec<Q>, pub wp: Vec<V3> }

/// MMD (left-handed, faces -Z) -> game (right-handed, faces +Z): mirror z
pub fn mir_v(v: V3) -> V3 { [v[0], v[1], -v[2]] }
pub fn mir_q(q: Q) -> Q { Q::new(-q.x, -q.y, q.z, q.w) }

impl Mmd {
    pub fn new(p: pmx::Pmx) -> Mmd {
        let b = p.bones;
        let mut order: Vec<usize> = (0..b.len()).collect();
        order.sort_by_key(|&i| (b[i].flags & 0x1000 != 0, b[i].layer, i)); // after-physics bones last
        let iks: Vec<usize> = order.iter().copied().filter(|&i| b[i].ik.is_some()).collect();
        let paths = iks.iter().map(|&k| {
            let ik = b[k].ik.as_ref().unwrap();
            let links: Vec<usize> = ik.links.iter().map(|l| l.bone).collect();
            let mut path = vec![ik.target];
            let mut c = ik.target;
            while let Some(p) = b[c].parent { path.push(p); c = p; if links.iter().all(|l| path.contains(l)) { break; } }
            path.reverse(); path
        }).collect();
        let idx = b.iter().enumerate().map(|(i, x)| (x.name.clone(), i)).collect::<std::collections::HashMap<_, _>>();
        let mut trest = vec![QI; b.len()];
        for (arm, elbow, tx) in [("左腕", "左ひじ", 1.0), ("右腕", "右ひじ", -1.0)] {
            if let (Some(&a), Some(&e)) = (idx.get(arm), idx.get(elbow)) {
                let r = Q::between(sub(b[e].pos, b[a].pos), [tx, 0.0, 0.0]);
                for i in 0..b.len() { if Self::is_under(&b, i, a) { trest[i] = r; } }
            }
        }
        Mmd { b, order, iks, paths, idx, trest }
    }
    fn is_under(b: &[pmx::Bone], mut i: usize, a: usize) -> bool {
        loop { if i == a { return true; } match b[i].parent { Some(p) => i = p, None => return false } }
    }

    /// pose at (fractional) frame f
    pub fn pose(&self, v: &Bound, f: f64) -> Pose {
        let n = self.b.len();
        let mut at = vec![[0.0; 3]; n]; let mut ar = vec![QI; n];
        for (i, k) in v.keys.iter().enumerate() { if let Some(k) = k { let (t, r) = vmd::sample_bone(k, f); at[i] = t; ar[i] = r; } }
        for (i, k) in &v.folds { let (_, r) = vmd::sample_bone(k, f); ar[*i] = r.mul(ar[*i]); }
        // 全ての親 places the dancer on the video's stage: keep its turn, drop its offset so she dances at the origin
        if let Some(&i) = self.idx.get("全ての親") { at[i] = [0.0; 3]; }
        let mut ov: Vec<Option<Q>> = vec![None; n];
        let mut st = St { lr: vec![QI; n], wr: vec![QI; n], wp: vec![[0.0; 3]; n] };
        self.fk(&at, &ar, &ov, &mut st);
        for (j, &k) in self.iks.iter().enumerate() {
            if !v.ik_on(&self.b[k].name, f) { continue; }
            self.ccd(k, &self.paths[j], &mut ov, &mut st);
            self.fk(&at, &ar, &ov, &mut st);   // bones below the chain (toes) follow before the next IK
        }
        self.fk(&at, &ar, &ov, &mut st);
        Pose { wr: st.wr, wp: st.wp }
    }

    fn fk(&self, at: &[V3], ar: &[Q], ov: &[Option<Q>], st: &mut St) {
        for &i in &self.order {
            let bn = &self.b[i];
            let mut r = ov[i].unwrap_or(ar[i]);
            let mut t = at[i];
            if let Some((g, k)) = bn.grant {
                if bn.grant_rot { r = r.mul(st.lr[g].pow(k)).normalize(); }
                if bn.grant_move { t = add(t, mul(at[g], k)); }
            }
            st.lr[i] = r;
            self.world(i, t, st);
        }
    }
    fn world(&self, i: usize, t: V3, st: &mut St) {
        let bn = &self.b[i];
        match bn.parent {
            Some(p) => { st.wr[i] = st.wr[p].mul(st.lr[i]).normalize(); st.wp[i] = add(st.wp[p], st.wr[p].rot(add(sub(bn.pos, self.b[p].pos), t))); }
            None => { st.wr[i] = st.lr[i]; st.wp[i] = add(bn.pos, t); }
        }
    }

    fn ccd(&self, k: usize, path: &[usize], ov: &mut [Option<Q>], st: &mut St) {
        let ik = self.b[k].ik.as_ref().unwrap();
        let goal = st.wp[k];
        // translation offsets along the path stay as in the FK pass: recover them from the current worlds
        let toff: Vec<V3> = path.iter().map(|&i| match self.b[i].parent {
            Some(p) => { let d = st.wr[p].conj().rot(sub(st.wp[i], st.wp[p])); sub(d, sub(self.b[i].pos, self.b[p].pos)) }
            None => sub(st.wp[i], self.b[i].pos),
        }).collect();
        for _it in 0..ik.loops.max(1) {
            for l in &ik.links {
                let lb = l.bone;
                let lp = st.wp[lb]; let inv = st.wr[lb].conj();
                let vt = inv.rot(sub(st.wp[ik.target], lp)); let vg = inv.rot(sub(goal, lp));
                let cur = st.lr[lb];
                let new = match l.limit {
                    Some((lo, hi)) if lo[1] == 0.0 && hi[1] == 0.0 && lo[2] == 0.0 && hi[2] == 0.0 => {
                        // knee: rotation about the local x axis only, inside its limits
                        let mut a = (vt[1] * vg[2] - vt[2] * vg[1]).atan2(vt[1] * vg[1] + vt[2] * vg[2]);
                        let lim = ik.limit_angle;
                        a = a.clamp(-lim, lim);
                        let cx = 2.0 * cur.x.atan2(cur.w);
                        let nx = (cx + a).clamp(lo[0].min(hi[0]), lo[0].max(hi[0]));
                        Q::axis_angle([1.0, 0.0, 0.0], nx)
                    }
                    _ => {
                        let (a, b) = (norm(vt), norm(vg));
                        let ang = dot(a, b).clamp(-1.0, 1.0).acos().min(ik.limit_angle);
                        let ax = cross(a, b);
                        if ang < 1e-7 || len(ax) < 1e-12 { continue; }
                        cur.mul(Q::axis_angle(ax, ang)).normalize()
                    }
                };
                ov[lb] = Some(new); st.lr[lb] = new;
                let s = path.iter().position(|&x| x == lb).unwrap_or(0);
                for (j, &i) in path.iter().enumerate().skip(s) { self.world(i, toff[j], st); }
            }
            if len(sub(st.wp[ik.target], goal)) < 1e-5 { break; }
        }
        if std::env::var("MC_DEBUG").is_ok() { eprintln!("ik {} target {} residual {:.4} path {:?}", self.b[k].name, self.b[ik.target].name, len(sub(st.wp[ik.target], goal)), path); }
    }
}

struct St { lr: Vec<Q>, wr: Vec<Q>, wp: Vec<V3> }

/// VMD keys bound to model bones
pub struct Bound<'a> {
    pub keys: Vec<Option<&'a [vmd::BoneKey]>>,
    ik: Vec<(u32, std::collections::HashMap<String, bool>)>,
    /// keyed bones the model lacks, folded into model bones: (model bone, keys) applied before the bone's own rotation
    pub folds: Vec<(usize, &'a [vmd::BoneKey])>,
    pub fold_names: Vec<String>,
}
/// standard MMD bones that some models lack -> the model bone(s) their rotation is folded into
const FOLDS: &[(&str, &[&str])] = &[("上半身1", &["上半身2"]), ("腰", &["上半身", "下半身"]), ("上半身3", &["首"])];
impl<'a> Bound<'a> {
    pub fn new(m: &Mmd, v: &'a vmd::Vmd) -> Bound<'a> {
        let keys = m.b.iter().map(|b| v.bones.get(&b.name).map(|k| k.as_slice())).collect();
        let ik = v.ik.iter().map(|(f, l)| (*f, l.iter().cloned().collect())).collect();
        let mut folds = vec![]; let mut fold_names = vec![];
        for (src, dst) in FOLDS {
            if m.idx.contains_key(*src) { continue; }
            if let Some(k) = v.bones.get(*src) {
                if k.iter().all(|x| x.rot.angle() < 1e-4) { continue; }
                for d in *dst { if let Some(&i) = m.idx.get(*d) { folds.push((i, k.as_slice())); } }
                fold_names.push(if *src == "腰" { "the waist bone into the upper and lower body".to_string() } else { "an extra upper-body bone into the chest".to_string() });
            }
        }
        Bound { keys, ik, folds, fold_names }
    }
    fn ik_on(&self, name: &str, f: f64) -> bool {
        let i = self.ik.partition_point(|k| k.0 as f64 <= f);
        if i == 0 { return true; }
        *self.ik[i - 1].1.get(name).unwrap_or(&true)
    }
}

/// hunter pose: local rotation per hunter bone index, root translation (bone 0)
pub struct Hunter { pub sk: Vec<skel::HBone>, pub map: Vec<Option<usize>>, pub scale: f64, pub hip_mmd: usize }
pub struct HPose { pub lr: Vec<Q>, pub root: V3, pub wr: Vec<Q>, pub wp: Vec<V3> }

impl Hunter {
    pub fn new(sk: Vec<skel::HBone>, m: &Mmd) -> Result<Hunter, String> {
        let map = sk.iter().map(|h| BONE_MAP.iter().find(|x| x.0 == h.id).and_then(|x| m.idx.get(x.1).copied())).collect();
        let hip = *m.idx.get("下半身").ok_or("the MMD model has no 下半身 bone")?;
        let hy = m.b[hip].pos[1];
        if !(hy > 0.01) { return Err("the model's hip bone is at floor height, so its size cannot be measured".into()); }
        Ok(Hunter { scale: HUNTER_HIP_CM / hy, sk, map, hip_mmd: hip })
    }
    pub fn pose(&self, m: &Mmd, p: &Pose) -> HPose {
        let n = self.sk.len();
        let mut wr = vec![QI; n]; let mut lr = vec![QI; n]; let mut wp = vec![[0.0; 3]; n];
        let root = mul(mir_v(p.wp[self.hip_mmd]), self.scale);
        for i in 0..n {
            let pw = self.sk[i].parent.map(|q| wr[q]).unwrap_or(QI);
            if self.sk[i].id == 0 { wr[i] = pw; lr[i] = QI; }
            else if let Some(mi) = self.map[i] {
                let d = mir_q(p.wr[mi].mul(m.trest[mi].conj()));
                wr[i] = d.normalize();
                lr[i] = pw.conj().mul(wr[i]).normalize();
            } else { wr[i] = pw; }
            let t = if self.sk[i].id == 0 { root } else { self.sk[i].off };
            wp[i] = match self.sk[i].parent { Some(q) => add(wp[q], wr[q].rot(t)), None => t };
        }
        HPose { lr, root, wr, wp }
    }
    /// hunter pose from local rotations (identity where not given) and a root position
    pub fn pose_local(&self, rots: &[(i32, Q)], root: V3) -> HPose {
        let n = self.sk.len();
        let mut wr = vec![QI; n]; let mut lr = vec![QI; n]; let mut wp = vec![[0.0; 3]; n];
        for i in 0..n {
            if let Some(&(_, q)) = rots.iter().find(|x| x.0 == self.sk[i].id) { lr[i] = q; }
            let pw = self.sk[i].parent.map(|q| wr[q]).unwrap_or(QI);
            wr[i] = pw.mul(lr[i]).normalize();
            let t = if self.sk[i].id == 0 { root } else { self.sk[i].off };
            wp[i] = match self.sk[i].parent { Some(q) => add(wp[q], wr[q].rot(t)), None => t };
        }
        HPose { lr, root, wr, wp }
    }
    pub fn index_of(&self, id: i32) -> Option<usize> { self.sk.iter().position(|h| h.id == id) }
}
