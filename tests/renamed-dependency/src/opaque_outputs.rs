//! Ordinary opaque outputs work in independent consumers with core alone.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]
#![forbid(async_fn_in_trait)]

extern crate core;
extern crate ease;

pub struct Window<'data, T: 'data, const N: usize> {
    values: &'data [T; N],
}

#[ease::method]
pub fn items<'view, 'data, T: 'data, const N: usize>(
    window: &'view Window<'data, T, N>,
) -> impl core::iter::DoubleEndedIterator<Item = &'view T> + 'view
where
    'data: 'view,
{
    window.values.iter()
}

#[ease::method]
pub fn into_items<'data, T: 'data, const N: usize>(
    window: Window<'data, T, N>,
) -> impl core::iter::DoubleEndedIterator<Item = &'data T> + 'data {
    window.values.iter()
}

#[ease::method]
pub async fn delayed<'view, 'data, T: 'data, const N: usize>(
    window: &'view Window<'data, T, N>,
) -> core::option::Option<impl core::iter::Iterator<Item = &'view T> + 'view>
where
    'data: 'view,
{
    core::future::ready(()).await;
    core::option::Option::Some(window.values.iter())
}

#[ease::extension(pub ByteExt)]
impl [u8] {
    fn selected(&self) -> impl core::iter::DoubleEndedIterator<Item = &u8> + '_ {
        self.iter()
    }

    fn prepared(&self) -> impl core::future::Future<Output = usize> + core::marker::Send + '_ {
        core::future::ready(self.len())
    }

    async fn delayed(
        &self,
    ) -> core::option::Option<impl core::iter::DoubleEndedIterator<Item = u8> + '_> {
        core::future::ready(()).await;
        core::option::Option::Some(core::iter::Iterator::copied(self.iter()))
    }
}

pub fn sendable<T: ByteExt + ?core::marker::Sized>(
    input: &T,
) -> impl core::future::Future<Output = usize> + core::marker::Send + '_ {
    input.prepared()
}

pub async fn exercise() -> bool {
    let bytes = [2_u8, 3, 5];
    let window = Window { values: &bytes };
    let direct = core::iter::Iterator::count(items(&window));
    let method = core::iter::Iterator::count(window.items());
    let delayed = window.delayed().await;
    let delayed_count = core::iter::Iterator::count(delayed.unwrap());
    let mut retained = window.into_items();
    let retained_last = core::iter::DoubleEndedIterator::next_back(&mut retained);
    let selected_count = core::iter::Iterator::count(ByteExt::selected(bytes.as_slice()));
    let async_count = core::iter::Iterator::count(bytes.as_slice().delayed().await.unwrap());
    direct == 3
        && method == direct
        && delayed_count == 3
        && retained_last == core::option::Option::Some(&5)
        && selected_count == 3
        && async_count == 3
        && sendable(bytes.as_slice()).await == 3
}
