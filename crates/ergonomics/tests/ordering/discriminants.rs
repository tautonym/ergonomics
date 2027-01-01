use std::cmp::Ordering;

const fn first_tag() -> i16 {
    -40
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[repr(i16)]
enum Wire<T> {
    Last(T) = 900,
    First { value: T } = first_tag(),
    Next,
    Middle() = 80,
    Following {},
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
#[repr(i16)]
enum StandardWire<T> {
    Last(T) = 900,
    First { value: T } = first_tag(),
    Next,
    Middle() = 80,
    Following {},
}

#[test]
fn explicit_dataful_discriminants_and_implicit_successors_match_builtin_ordering() {
    let actual = [
        Wire::Last(0),
        Wire::Last(1),
        Wire::First { value: 9 },
        Wire::Next,
        Wire::Middle(),
        Wire::Following {},
    ];
    let expected = [
        StandardWire::Last(0),
        StandardWire::Last(1),
        StandardWire::First { value: 9 },
        StandardWire::Next,
        StandardWire::Middle(),
        StandardWire::Following {},
    ];
    for (i, left) in actual.iter().enumerate() {
        for (j, right) in actual.iter().enumerate() {
            assert_eq!(left.cmp(right), expected[i].cmp(&expected[j]));
            assert_eq!(
                left.partial_cmp(right),
                expected[i].partial_cmp(&expected[j])
            );
        }
    }
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[repr(i64)]
enum SignedTag {
    Maximum = i64::MAX,
    Minimum = i64::MIN,
    Next,
    Zero = 0,
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[repr(u64)]
enum UnsignedTag {
    Maximum = u64::MAX,
    Middle = (i64::MAX as u64) + 1,
    Following,
    Minimum = 0,
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[repr(C, i8)]
enum CombinedRepr {
    High(u8) = 100,
    Low { value: u8 } = -100,
    Next,
}

#[test]
fn signed_and_unsigned_extremes_keep_their_actual_discriminant_order() {
    assert!(SignedTag::Minimum < SignedTag::Next);
    assert!(SignedTag::Next < SignedTag::Zero);
    assert!(SignedTag::Zero < SignedTag::Maximum);
    assert!(UnsignedTag::Minimum < UnsignedTag::Middle);
    assert!(UnsignedTag::Middle < UnsignedTag::Following);
    assert!(UnsignedTag::Following < UnsignedTag::Maximum);
    assert_eq!(
        UnsignedTag::Maximum.cmp(&UnsignedTag::Minimum),
        Ordering::Greater
    );
    assert!(CombinedRepr::Low { value: 255 } < CombinedRepr::Next);
    assert!(CombinedRepr::Next < CombinedRepr::High(0));
    assert!(CombinedRepr::High(1) < CombinedRepr::High(2));
}

macro_rules! first_discriminant {
    () => {
        -5
    };
}

// The macro expands once in a named constant. The derives can safely reference
// that value without replaying opaque macro input in a generated method.
const FIRST_DISCRIMINANT: isize = first_discriminant!();

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum DefaultTag {
    Last = 42,
    First = FIRST_DISCRIMINANT,
    Next,
}

#[test]
fn fieldless_enums_without_a_repr_use_discriminant_values() {
    assert!(DefaultTag::First < DefaultTag::Next);
    assert!(DefaultTag::Next < DefaultTag::Last);
}

macro_rules! signed_boundary_enum {
    ($($variant:ident),* $(,)?) => {
        #[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
        #[repr(i8)]
        enum SignedBoundary {
            Minimum = -128,
            $($variant),*
        }

        fn signed_boundary_values() -> [SignedBoundary; 256] {
            [SignedBoundary::Minimum, $(SignedBoundary::$variant),*]
        }
    };
}

signed_boundary_enum!(
    V001, V002, V003, V004, V005, V006, V007, V008, V009, V010, V011, V012, V013, V014, V015, V016,
    V017, V018, V019, V020, V021, V022, V023, V024, V025, V026, V027, V028, V029, V030, V031, V032,
    V033, V034, V035, V036, V037, V038, V039, V040, V041, V042, V043, V044, V045, V046, V047, V048,
    V049, V050, V051, V052, V053, V054, V055, V056, V057, V058, V059, V060, V061, V062, V063, V064,
    V065, V066, V067, V068, V069, V070, V071, V072, V073, V074, V075, V076, V077, V078, V079, V080,
    V081, V082, V083, V084, V085, V086, V087, V088, V089, V090, V091, V092, V093, V094, V095, V096,
    V097, V098, V099, V100, V101, V102, V103, V104, V105, V106, V107, V108, V109, V110, V111, V112,
    V113, V114, V115, V116, V117, V118, V119, V120, V121, V122, V123, V124, V125, V126, V127, V128,
    V129, V130, V131, V132, V133, V134, V135, V136, V137, V138, V139, V140, V141, V142, V143, V144,
    V145, V146, V147, V148, V149, V150, V151, V152, V153, V154, V155, V156, V157, V158, V159, V160,
    V161, V162, V163, V164, V165, V166, V167, V168, V169, V170, V171, V172, V173, V174, V175, V176,
    V177, V178, V179, V180, V181, V182, V183, V184, V185, V186, V187, V188, V189, V190, V191, V192,
    V193, V194, V195, V196, V197, V198, V199, V200, V201, V202, V203, V204, V205, V206, V207, V208,
    V209, V210, V211, V212, V213, V214, V215, V216, V217, V218, V219, V220, V221, V222, V223, V224,
    V225, V226, V227, V228, V229, V230, V231, V232, V233, V234, V235, V236, V237, V238, V239, V240,
    V241, V242, V243, V244, V245, V246, V247, V248, V249, V250, V251, V252, V253, V254, V255,
);

#[test]
fn implicit_discriminants_span_the_entire_signed_repr_without_offset_truncation() {
    let values = signed_boundary_values();
    for adjacent in values.windows(2) {
        assert_eq!(adjacent[0].cmp(&adjacent[1]), Ordering::Less);
        assert_eq!(adjacent[0].partial_cmp(&adjacent[1]), Some(Ordering::Less));
    }
    assert_eq!(values[0].cmp(&values[255]), Ordering::Less);
    assert_eq!(values[255].cmp(&values[0]), Ordering::Greater);
}
