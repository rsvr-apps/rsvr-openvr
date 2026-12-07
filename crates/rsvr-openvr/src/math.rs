//! Small helpers for OpenVR's matrix and vector types.
//!
//! OpenVR uses right-handed, Y-up, meters. `HmdMatrix34_t.m` is row-major
//! 3x4: the left 3x3 is rotation (and scale), column 3 is translation.

use crate::sys::{HmdMatrix34_t, HmdQuaternion_t, HmdVector3_t};

/// The identity transform.
pub const fn identity() -> HmdMatrix34_t {
    HmdMatrix34_t { m: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]] }
}

/// A pure translation.
pub const fn translation(x: f32, y: f32, z: f32) -> HmdMatrix34_t {
    HmdMatrix34_t { m: [[1.0, 0.0, 0.0, x], [0.0, 1.0, 0.0, y], [0.0, 0.0, 1.0, z]] }
}

/// The translation part of a transform.
pub fn position(m: &HmdMatrix34_t) -> [f32; 3] {
    [m.m[0][3], m.m[1][3], m.m[2][3]]
}

/// `a * b`: apply `b`, then `a` (e.g. `origin_to_device * device_to_overlay`).
pub fn mul(a: &HmdMatrix34_t, b: &HmdMatrix34_t) -> HmdMatrix34_t {
    let mut r = HmdMatrix34_t::default();
    for i in 0..3 {
        for j in 0..4 {
            r.m[i][j] = a.m[i][0] * b.m[0][j] + a.m[i][1] * b.m[1][j] + a.m[i][2] * b.m[2][j] + if j == 3 { a.m[i][3] } else { 0.0 };
        }
    }
    r
}

/// Inverse of a rigid transform (rotation + translation, no scale).
pub fn inverse_rigid(m: &HmdMatrix34_t) -> HmdMatrix34_t {
    let mut r = HmdMatrix34_t::default();
    for i in 0..3 {
        for j in 0..3 {
            r.m[i][j] = m.m[j][i];
        }
    }
    for row in &mut r.m {
        row[3] = -(row[0] * m.m[0][3] + row[1] * m.m[1][3] + row[2] * m.m[2][3]);
    }
    r
}

/// Rotation about the Y (up) axis by `radians`, i.e. yaw.
pub fn yaw(radians: f32) -> HmdMatrix34_t {
    let (s, c) = radians.sin_cos();
    HmdMatrix34_t { m: [[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0]] }
}

/// The rotation of a transform as a unit quaternion.
pub fn rotation(m: &HmdMatrix34_t) -> HmdQuaternion_t {
    let a = &m.m;
    let tr = a[0][0] + a[1][1] + a[2][2];
    let (w, x, y, z) = if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        (0.25 * s, (a[2][1] - a[1][2]) / s, (a[0][2] - a[2][0]) / s, (a[1][0] - a[0][1]) / s)
    } else if a[0][0] > a[1][1] && a[0][0] > a[2][2] {
        let s = (1.0 + a[0][0] - a[1][1] - a[2][2]).sqrt() * 2.0;
        ((a[2][1] - a[1][2]) / s, 0.25 * s, (a[0][1] + a[1][0]) / s, (a[0][2] + a[2][0]) / s)
    } else if a[1][1] > a[2][2] {
        let s = (1.0 + a[1][1] - a[0][0] - a[2][2]).sqrt() * 2.0;
        ((a[0][2] - a[2][0]) / s, (a[0][1] + a[1][0]) / s, 0.25 * s, (a[1][2] + a[2][1]) / s)
    } else {
        let s = (1.0 + a[2][2] - a[0][0] - a[1][1]).sqrt() * 2.0;
        ((a[1][0] - a[0][1]) / s, (a[0][2] + a[2][0]) / s, (a[1][2] + a[2][1]) / s, 0.25 * s)
    };
    HmdQuaternion_t { w: w as f64, x: x as f64, y: y as f64, z: z as f64 }
}

pub fn vec3(x: f32, y: f32, z: f32) -> HmdVector3_t {
    HmdVector3_t { v: [x, y, z] }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &HmdMatrix34_t, b: &HmdMatrix34_t) -> bool {
        a.m.iter().flatten().zip(b.m.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-5)
    }

    #[test]
    fn inverse_undoes_transform() {
        let t = mul(&translation(1.0, 2.0, 3.0), &yaw(0.7));
        assert!(close(&mul(&t, &inverse_rigid(&t)), &identity()));
        assert_eq!(position(&t), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn yaw_quaternion() {
        let q = rotation(&yaw(core::f32::consts::FRAC_PI_2));
        assert!((q.w - (0.5f64).sqrt()).abs() < 1e-5 && (q.y - (0.5f64).sqrt()).abs() < 1e-5);
    }
}
