use core::fmt;

struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(display, bound())]
struct NoInference<T>(T);

impl<T> fmt::Display for NoInference<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("no field bounds")
    }
}

#[test]
fn empty_authored_bounds_replace_inference_when_display_is_unconditional() {
    let value = NoInference(Opaque);
    assert_eq!(format!("{value:?}"), "no field bounds");
    assert!(matches!(value.0, Opaque));
}

trait Label {
    fn label(&self) -> &'static str;
}

impl Label for Opaque {
    fn label(&self) -> &'static str {
        "authored owner bound"
    }
}

#[derive(ergonomics::Debug)]
#[debug(display, bound(Self: fmt::Display))]
struct ExplicitOwner<T>(T);

impl<T: Label> fmt::Display for ExplicitOwner<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0.label())
    }
}

#[test]
fn an_authored_owner_bound_does_not_invent_payload_formatting_bounds() {
    assert_eq!(
        format!("{:?}", ExplicitOwner(Opaque)),
        "authored owner bound"
    );
}

#[derive(ergonomics::Debug)]
#[debug(display)]
struct Borrowed<'a, T: ?Sized, const N: usize>
where
    T: 'a,
{
    context: &'a T,
    bytes: &'a [u8; N],
}

impl<T: ?Sized, const N: usize> fmt::Display for Borrowed<'_, T, N> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} bytes", self.bytes.len())
    }
}

#[test]
fn inferred_owner_bounds_preserve_lifetimes_consts_and_existing_where_clauses() {
    let context = [Opaque, Opaque];
    let value: Borrowed<'_, [Opaque], 3> = Borrowed {
        context: &context,
        bytes: &[1, 2, 3],
    };
    assert_eq!(format!("{value:?}"), "3 bytes");
    assert_eq!(value.context.len(), 2);
}
