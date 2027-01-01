use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub const VALUES: [u64; 16] = [
    0,
    1,
    2,
    7,
    8,
    255,
    256,
    65_535,
    65_536,
    u32::MAX as u64 - 1,
    u32::MAX as u64,
    u32::MAX as u64 + 1,
    1 << 40,
    u64::MAX / 2,
    u64::MAX - 1,
    u64::MAX,
];

#[derive(Debug, Eq, PartialEq)]
pub struct Arithmetic {
    pub left: u64,
    pub right: u64,
    pub sum: Option<u64>,
    pub difference: Option<u64>,
}

pub fn arithmetic<C: Copy>(
    new: fn(u64) -> C,
    get: fn(C) -> u64,
    add: fn(C, C) -> Option<C>,
    subtract: fn(C, C) -> Option<C>,
) -> Vec<Arithmetic> {
    let mut observations = Vec::new();
    for left in VALUES {
        for right in VALUES {
            observations.push(Arithmetic {
                left,
                right,
                sum: add(new(left), new(right)).map(get),
                difference: subtract(new(left), new(right)).map(get),
            });
        }
    }
    observations
}

pub fn hash<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
