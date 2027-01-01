//! Async extension groups compile with core alone and ordinary trait imports.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]
#![forbid(async_fn_in_trait)]

extern crate core;
extern crate ease;

pub struct Holder<'data, T: ?core::marker::Sized + 'data, const N: usize> {
    value: &'data T,
    bytes: [u8; N],
}

#[ease::extension(pub HolderExt)]
impl<'data, T: ?core::marker::Sized + 'data, const N: usize> Holder<'data, T, N> {
    fn width(&self) -> usize {
        N
    }

    async fn stored(&self) -> &'data T {
        core::future::ready(()).await;
        self.value
    }

    async fn labelled<'call, U>(
        &'call self,
        value: U,
        label: &'call str,
    ) -> (&'data T, U, &'call str) {
        core::future::ready(()).await;
        (self.value, value, label)
    }

    async fn into_view(self) -> &'data T {
        core::future::ready(()).await;
        self.value
    }

    async fn with_bytes(value: &'data T, bytes: [u8; N]) -> Self
    where
        Self: core::marker::Sized,
    {
        core::future::ready(()).await;
        Self { value, bytes }
    }

    async fn replace_first(&mut self, value: u8) -> u8 {
        core::future::ready(()).await;
        core::mem::replace(&mut self.bytes[0], value)
    }
}

#[ease::extension(pub SliceExt)]
impl<T> [T] {
    async fn selected<'call>(&'call self, index: usize) -> core::option::Option<&'call T>
    where
        T: 'call,
    {
        core::future::ready(()).await;
        self.get(index)
    }
}

#[ease::extension(pub ArrayExt)]
impl<const N: usize> [u8; N] {
    async fn resized<const M: usize>(&self, fill: u8) -> [u8; M] {
        core::future::ready(()).await;
        core::array::from_fn(|index| self.get(index).copied().unwrap_or(fill))
    }

    async fn inspected<R>(&self, inspect: impl core::ops::FnOnce(&[u8; N]) -> R) -> R {
        core::future::ready(()).await;
        inspect(self)
    }
}

pub async fn exercise() -> bool {
    let mut holder = Holder::with_bytes("borrowed", [3, 4]).await;
    let stored = holder.stored().await;
    let labelled = holder.labelled(11_u16, "tag").await;
    let direct = HolderExt::labelled(&holder, 11_u16, "tag").await;
    let matching = labelled == direct;
    let width = holder.width();
    let previous = holder.replace_first(7).await;
    let consumed = holder.into_view().await;
    let bytes = [2_u8, 3, 4];
    let selected = <[u8] as SliceExt<u8>>::selected(&bytes, 1).await;
    let resized = <[u8; 3] as ArrayExt<3>>::resized::<5>(&bytes, 9).await;
    let total = bytes
        .inspected(|values| values[0] + values[1] + values[2])
        .await;
    matching
        && stored == "borrowed"
        && consumed == stored
        && width == 2
        && previous == 3
        && selected == core::option::Option::Some(&3)
        && resized == [2, 3, 4, 9, 9]
        && total == 9
}
