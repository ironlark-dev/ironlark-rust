use crate::bindings::server::ironlark::host::types;
use crate::math::{Quat, Rgba, Vec3};

impl From<Vec3> for types::Vec3 {
    fn from(v: Vec3) -> Self {
        types::Vec3 {
            x: v.x,
            y: v.y,
            z: v.z,
        }
    }
}

impl From<types::Vec3> for Vec3 {
    fn from(v: types::Vec3) -> Self {
        Vec3 {
            x: v.x,
            y: v.y,
            z: v.z,
        }
    }
}

impl From<Quat> for types::Quat {
    fn from(q: Quat) -> Self {
        types::Quat {
            x: q.x,
            y: q.y,
            z: q.z,
            w: q.w,
        }
    }
}

impl From<types::Quat> for Quat {
    fn from(q: types::Quat) -> Self {
        Quat {
            x: q.x,
            y: q.y,
            z: q.z,
            w: q.w,
        }
    }
}

impl From<Rgba> for types::Rgba {
    fn from(c: Rgba) -> Self {
        types::Rgba {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        }
    }
}

impl From<types::Rgba> for Rgba {
    fn from(c: types::Rgba) -> Self {
        Rgba {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        }
    }
}
