//! small 3D math in f64: vectors, quaternions (x, y, z, w), 3x3 matrices (column vectors)
pub type V3 = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q { pub x: f64, pub y: f64, pub z: f64, pub w: f64 }
pub const QI: Q = Q { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V3, k: f64) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
pub fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn len(a: V3) -> f64 { dot(a, a).sqrt() }
pub fn norm(a: V3) -> V3 { let l = len(a); if l > 1e-12 { mul(a, 1.0 / l) } else { a } }
impl Q {
    pub fn new(x: f64, y: f64, z: f64, w: f64) -> Q { Q { x, y, z, w } }
    pub fn mul(self, b: Q) -> Q {
        let a = self;
        Q { w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z, x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
            y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x, z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w }
    }
    pub fn conj(self) -> Q { Q { x: -self.x, y: -self.y, z: -self.z, w: self.w } }
    pub fn dot(self, b: Q) -> f64 { self.x * b.x + self.y * b.y + self.z * b.z + self.w * b.w }
    pub fn neg(self) -> Q { Q { x: -self.x, y: -self.y, z: -self.z, w: -self.w } }
    pub fn normalize(self) -> Q { let l = self.dot(self).sqrt(); if l < 1e-12 { QI } else { Q { x: self.x / l, y: self.y / l, z: self.z / l, w: self.w / l } } }
    pub fn rot(self, v: V3) -> V3 { let p = Q { x: v[0], y: v[1], z: v[2], w: 0.0 }; let r = self.mul(p).mul(self.conj()); [r.x, r.y, r.z] }
    pub fn axis_angle(axis: V3, ang: f64) -> Q { let a = norm(axis); let s = (ang / 2.0).sin(); Q { x: a[0] * s, y: a[1] * s, z: a[2] * s, w: (ang / 2.0).cos() } }
    /// shortest rotation taking direction a to direction b
    pub fn between(a: V3, b: V3) -> Q {
        let (a, b) = (norm(a), norm(b)); let c = cross(a, b); let d = dot(a, b);
        if d < -0.999999 { let ax = if a[0].abs() < 0.9 { cross(a, [1.0, 0.0, 0.0]) } else { cross(a, [0.0, 1.0, 0.0]) }; return Q::axis_angle(ax, std::f64::consts::PI); }
        Q { x: c[0], y: c[1], z: c[2], w: 1.0 + d }.normalize()
    }
    pub fn slerp(self, b: Q, t: f64) -> Q {
        let mut b = b; let mut d = self.dot(b);
        if d < 0.0 { b = b.neg(); d = -d; }
        if d > 0.9995 { return Q { x: self.x + (b.x - self.x) * t, y: self.y + (b.y - self.y) * t, z: self.z + (b.z - self.z) * t, w: self.w + (b.w - self.w) * t }.normalize(); }
        let th = d.acos(); let s = th.sin(); let (k0, k1) = (((1.0 - t) * th).sin() / s, (t * th).sin() / s);
        Q { x: self.x * k0 + b.x * k1, y: self.y * k0 + b.y * k1, z: self.z * k0 + b.z * k1, w: self.w * k0 + b.w * k1 }
    }
    /// q^t: same axis, angle times t (t may be negative)
    pub fn pow(self, t: f64) -> Q {
        let q = if self.w < 0.0 { self.neg() } else { self };
        let s = (q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
        if s < 1e-12 { return QI; }
        let a = 2.0 * s.atan2(q.w);
        Q::axis_angle([q.x, q.y, q.z], a * t)
    }
    pub fn angle(self) -> f64 { 2.0 * self.w.abs().min(1.0).acos() }
}
