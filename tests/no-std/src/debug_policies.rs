//! Omission and borrowed summaries require only core and authored callbacks.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Opaque;

pub struct Secret<'a>(pub &'a str);

fn label<'a>(secret: &'a Secret<'_>) -> &'a str {
    secret.0
}

fn byte_count<const N: usize>(_: &[u8; N]) -> usize {
    N
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Snapshot<'a, T: ?Sized, const N: usize> {
    #[debug(skip)]
    pub context: &'a T,
    #[debug(summary = label)]
    pub secret: Secret<'a>,
    #[debug(summary = byte_count::<N>)]
    pub bytes: [u8; N],
    #[debug(show)]
    pub enabled: bool,
}

fn size<T: ?Sized>(value: &T) -> usize {
    core::mem::size_of_val(value)
}

#[derive(ergonomics::Debug)]
pub struct Tail<T: ?Sized>(#[debug(summary = size::<T>)] pub T);

#[derive(ergonomics::Debug)]
pub struct Hidden<T: ?Sized>(#[debug(skip)] pub T);

pub fn exercise(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let opaque = [Opaque, Opaque];
    let snapshot: Snapshot<'_, [Opaque], 3> = Snapshot {
        context: &opaque,
        secret: Secret("public label"),
        bytes: [1, 2, 3],
        enabled: true,
    };
    let tail = Tail([Opaque, Opaque]);
    let tail: &Tail<[Opaque]> = &tail;
    let hidden = Hidden([Opaque]);
    let hidden: &Hidden<[Opaque]> = &hidden;
    let label = label(&snapshot.secret);
    let bytes = byte_count(&snapshot.bytes);
    let size = size(&tail.0);
    write!(
        writer,
        "{snapshot:?}; {tail:#?}; {hidden:?}; {label}/{bytes}/{size}"
    )
}
