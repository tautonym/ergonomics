#![deny(warnings)]
#![forbid(unsafe_code)]

use std::cmp::Ordering;
use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

macro_rules! self_discriminant_enum {
    ($visibility:vis $name:ident, $($derive:path),+ $(,)?) => {
        #[repr(C, i16)]
        #[derive(Debug, $($derive),+)]
        $visibility enum $name {
            Later { value: u8 } = (Self::BASE + 3),
            Next(u8),
            First = Self::BASE,
            Block = {
                const START: i16 = -7;
                const fn double(value: i16) -> i16 {
                    value * 2
                }
                double(START)
            },
            Penultimate = i16::MAX - 1,
            Last,
        }

        impl $name {
            const BASE: i16 = -90;
        }
    };
}

// Keep each reviewed macro expansion in one private child module. The manifest
// names its public enum; these private imports retain the comparison surface.
#[path = "ordering_regressions/derived_discriminants.rs"]
mod derived_discriminants;
#[path = "ordering_regressions/native_discriminants.rs"]
mod native_discriminants;

use derived_discriminants::SelfDiscriminants;
use native_discriminants::NativeSelfDiscriminants;

#[test]
fn self_and_const_block_discriminants_preserve_native_order_and_expression_context() {
    let own = [
        SelfDiscriminants::Later { value: 1 },
        SelfDiscriminants::Later { value: 2 },
        SelfDiscriminants::Next(0),
        SelfDiscriminants::Next(1),
        SelfDiscriminants::First,
        SelfDiscriminants::Block,
        SelfDiscriminants::Penultimate,
        SelfDiscriminants::Last,
    ];
    let native = [
        NativeSelfDiscriminants::Later { value: 1 },
        NativeSelfDiscriminants::Later { value: 2 },
        NativeSelfDiscriminants::Next(0),
        NativeSelfDiscriminants::Next(1),
        NativeSelfDiscriminants::First,
        NativeSelfDiscriminants::Block,
        NativeSelfDiscriminants::Penultimate,
        NativeSelfDiscriminants::Last,
    ];

    for (left, native_left) in own.iter().zip(&native) {
        for (right, native_right) in own.iter().zip(&native) {
            assert_eq!(left.cmp(right), native_left.cmp(native_right));
            assert_eq!(
                left.partial_cmp(right),
                native_left.partial_cmp(native_right)
            );
            assert_eq!(left == right, native_left == native_right);
        }
    }
}

static OWN_DROPS: AtomicUsize = AtomicUsize::new(0);
static NATIVE_DROPS: AtomicUsize = AtomicUsize::new(0);

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum DropDiscriminants {
    Last = 20,
    First = -4,
    Middle,
}

impl Drop for DropDiscriminants {
    fn drop(&mut self) {
        OWN_DROPS.fetch_add(1, AtomicOrdering::Relaxed);
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum NativeDropDiscriminants {
    Last = 20,
    First = -4,
    Middle,
}

impl Drop for NativeDropDiscriminants {
    fn drop(&mut self) {
        NATIVE_DROPS.fetch_add(1, AtomicOrdering::Relaxed);
    }
}

#[test]
fn fieldless_enum_ordering_borrows_values_that_cannot_be_cast_or_copied() {
    OWN_DROPS.store(0, AtomicOrdering::Relaxed);
    NATIVE_DROPS.store(0, AtomicOrdering::Relaxed);
    {
        let own = [
            DropDiscriminants::Last,
            DropDiscriminants::First,
            DropDiscriminants::Middle,
        ];
        let native = [
            NativeDropDiscriminants::Last,
            NativeDropDiscriminants::First,
            NativeDropDiscriminants::Middle,
        ];
        for (left, native_left) in own.iter().zip(&native) {
            for (right, native_right) in own.iter().zip(&native) {
                assert_eq!(left.cmp(right), native_left.cmp(native_right));
                assert_eq!(
                    left.partial_cmp(right),
                    native_left.partial_cmp(native_right)
                );
            }
        }
        assert_eq!(OWN_DROPS.load(AtomicOrdering::Relaxed), 0);
        assert_eq!(NATIVE_DROPS.load(AtomicOrdering::Relaxed), 0);
    }
    assert_eq!(OWN_DROPS.load(AtomicOrdering::Relaxed), 3);
    assert_eq!(NATIVE_DROPS.load(AtomicOrdering::Relaxed), 3);
}

// Independently implemented prerequisite traits can require more than a
// field's own ordering trait. Those requirements belong to the owner rather
// than becoming guessed extra bounds on the field's generic parameter.
#[derive(ergonomics::PartialOrd, ergonomics::Ord)]
#[partial_ord(bound(T: PartialOrd))]
#[ord(bound(T: Ord))]
struct ConditionalPrerequisites<T>(T);

impl<T: PartialEq + Clone> PartialEq for ConditionalPrerequisites<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: Eq + Clone> Eq for ConditionalPrerequisites<T> {}

fn conditional_partial_cmp<T: PartialOrd>(
    left: &ConditionalPrerequisites<T>,
    right: &ConditionalPrerequisites<T>,
) -> Option<Ordering>
where
    ConditionalPrerequisites<T>: PartialEq,
{
    left.partial_cmp(right)
}

fn conditional_cmp<T: Ord>(
    left: &ConditionalPrerequisites<T>,
    right: &ConditionalPrerequisites<T>,
) -> Ordering
where
    ConditionalPrerequisites<T>: Eq + PartialOrd,
{
    left.cmp(right)
}

#[test]
fn explicit_field_bounds_retain_independent_owner_prerequisites() {
    let left = ConditionalPrerequisites(2_u16);
    let right = ConditionalPrerequisites(5_u16);
    assert_eq!(conditional_partial_cmp(&left, &right), Some(Ordering::Less));
    assert_eq!(conditional_cmp(&left, &right), Ordering::Less);
}
