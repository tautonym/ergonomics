//! Retained Rust 2024 variant views and extraction consumers.

#[derive(ergonomics::Variants)]
pub enum Event<'a, T: ?Sized, const N: usize> {
    #[variant(is, as_ref, try_into)]
    Borrowed { value: &'a T, bytes: &'a [u8; N] },
    #[variant(is, as_ref, try_into)]
    Pair(u16, u8),
    #[variant(is, as_ref, try_into)]
    Ready,
}

pub fn borrowed_view<'e, 'a, T: ?Sized, const N: usize>(
    event: &'e Event<'a, T, N>,
) -> Option<(&'e &'a T, &'e &'a [u8; N])> {
    event.as_borrowed()
}

pub fn take_borrowed<'a, T: ?Sized, const N: usize>(
    event: Event<'a, T, N>,
) -> Result<(&'a T, &'a [u8; N]), Event<'a, T, N>> {
    event.try_into_borrowed()
}

pub fn pair_view<'e, T: ?Sized, const N: usize>(
    event: &'e Event<'_, T, N>,
) -> Option<(&'e u16, &'e u8)> {
    event.as_pair()
}

pub fn take_pair<'a, T: ?Sized, const N: usize>(
    event: Event<'a, T, N>,
) -> Result<(u16, u8), Event<'a, T, N>> {
    event.try_into_pair()
}
