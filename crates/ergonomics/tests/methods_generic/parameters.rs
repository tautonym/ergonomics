struct Packet<T, const N: usize> {
    value: T,
    bytes: [u8; N],
}

struct Nonclone(String);

#[ergonomics::method(name = attach)]
fn with_tag<U, T, const M: usize, const N: usize>(
    packet: Packet<T, N>,
    tag: U,
) -> (T, U, [u8; M], [u8; N]) {
    (packet.value, tag, [M as u8; M], packet.bytes)
}

#[ergonomics::method]
const fn width<T, const N: usize>(_packet: &Packet<T, N>) -> usize {
    N
}

const WIDTH: usize = Packet {
    value: 3_u8,
    bytes: [7; 5],
}
.width();

#[test]
fn method_turbofish_contains_only_remaining_parameters_in_original_order() {
    let packet = Packet {
        value: Nonclone(String::from("value")),
        bytes: [9; 4],
    };
    let observed = packet.attach::<_, 2>(Nonclone(String::from("tag")));
    assert_eq!(observed.0 .0, "value");
    assert_eq!(observed.1 .0, "tag");
    assert_eq!(observed.2, [2; 2]);
    assert_eq!(observed.3, [9; 4]);
    let direct = with_tag::<_, _, 2, 4>(
        Packet {
            value: Nonclone(String::from("value")),
            bytes: [9; 4],
        },
        Nonclone(String::from("tag")),
    );
    assert_eq!(observed.0 .0, direct.0 .0);
    assert_eq!(observed.1 .0, direct.1 .0);
    assert_eq!((observed.2, observed.3), (direct.2, direct.3));
}

#[test]
fn owner_const_parameter_stays_available_to_const_method_body() {
    assert_eq!(WIDTH, 5);
    let packet = Packet {
        value: (),
        bytes: [],
    };
    assert_eq!(packet.width(), width(&packet));
    assert_eq!(packet.width(), 0);
}

struct Flag<const ENABLED: bool, const MARK: char>;

#[ergonomics::method]
const fn label<const ENABLED: bool, const MARK: char>(_flag: &Flag<ENABLED, MARK>) -> (bool, char) {
    (ENABLED, MARK)
}

const LABEL: (bool, char) = Flag::<true, 'x'>.label();

#[test]
fn noninteger_const_owner_parameters_keep_their_identity() {
    assert_eq!(LABEL, (true, 'x'));
    assert_eq!(Flag::<false, 'y'>.label(), label(&Flag::<false, 'y'>));
}

mod shadowed {
    pub(super) struct N;
    pub(super) struct Buffer<const N: usize>(pub(super) [u8; N]);

    #[ergonomics::method]
    pub(super) const fn len<const N: usize>(buffer: &Buffer<{ N }>) -> usize {
        buffer.0.len()
    }
}

#[test]
fn braced_const_arguments_resist_a_same_named_module_type() {
    let _module_type = shadowed::N;
    let buffer = shadowed::Buffer([1; 3]);
    assert_eq!(buffer.len(), 3);
    assert_eq!(shadowed::len(&buffer), 3);
}

struct Marked<T, const N: usize, U>(T, [u8; N], U);

#[ergonomics::method]
fn order<U, const N: usize, T>(owner: Marked<T, N, U>) -> (T, U, usize) {
    (owner.0, owner.2, owner.1.len())
}

#[test]
fn owner_arguments_do_not_reorder_the_original_function_turbofish() {
    let owner = Marked(13_u16, [0; 2], String::from("last"));
    let observed = owner.order();
    assert_eq!(observed, (13, String::from("last"), 2));
    assert_eq!(
        order(Marked(13_u16, [0; 2], String::from("last"))),
        observed
    );
}

#[ergonomics::method]
fn describe<T, const N: usize>(packet: &Packet<T, N>, label: impl AsRef<str>) -> String {
    format!("{}:{}", label.as_ref(), packet.bytes.len())
}

#[test]
fn argument_position_impl_trait_remains_a_method_parameter() {
    let packet = Packet {
        value: (),
        bytes: [0; 3],
    };
    assert_eq!(packet.describe("small"), "small:3");
    assert_eq!(describe(&packet, String::from("owned")), "owned:3");
}
