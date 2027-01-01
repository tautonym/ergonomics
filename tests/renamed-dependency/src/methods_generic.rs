//! Generic owner partitioning compiles without std or an implicit prelude.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ease;

pub struct Holder<'data, T: ?core::marker::Sized, const N: usize> {
    value: &'data T,
    bytes: [u8; N],
}

#[ease::method]
pub const fn width<'data, T: ?core::marker::Sized, const N: usize>(
    _holder: &Holder<'data, T, N>,
) -> usize {
    N
}

#[ease::method]
pub fn view<'data, T: ?core::marker::Sized, const N: usize>(
    holder: &Holder<'data, T, N>,
) -> &'data T {
    holder.value
}

#[ease::method]
pub fn labelled<'data, 'call, T: ?core::marker::Sized, const N: usize, U>(
    holder: &'call Holder<'data, T, N>,
    value: U,
    label: &'call str,
) -> (&'data T, U, &'call str) {
    (holder.value, value, label)
}

#[ease::method]
pub fn replace_first<'data, T: ?core::marker::Sized, const N: usize>(
    holder: &mut Holder<'data, T, N>,
    value: u8,
) -> u8 {
    core::mem::replace(&mut holder.bytes[0], value)
}

#[ease::method]
pub async fn borrowed_async<'data, T: ?core::marker::Sized, const N: usize>(
    holder: &Holder<'data, T, N>,
) -> &'data T {
    core::future::ready(()).await;
    holder.value
}

#[ease::method]
pub async fn into_view<'data, T: ?core::marker::Sized, const N: usize>(
    holder: Holder<'data, T, N>,
) -> &'data T {
    core::future::ready(()).await;
    holder.value
}

pub const WIDTH: usize = Holder {
    value: &7_u8,
    bytes: [1; 3],
}
.width();

pub async fn exercise() -> bool {
    let mut holder = Holder {
        value: "borrowed",
        bytes: [3; 2],
    };
    let value = holder.view();
    let label = holder.labelled::<u16>(11, "tag");
    let direct = labelled(&holder, 11_u16, "tag");
    let matching = value == view(&holder) && label == direct;
    let previous = holder.replace_first(7);
    let borrowed = holder.borrowed_async().await;
    let async_direct = borrowed_async(&holder).await;
    let width = holder.width();
    let consumed = holder.into_view().await;
    let direct_consumed = into_view(Holder {
        value: "borrowed",
        bytes: [7; 2],
    })
    .await;
    matching
        && previous == 3
        && WIDTH == 3
        && width == 2
        && borrowed == async_direct
        && consumed == direct_consumed
        && consumed == "borrowed"
}
