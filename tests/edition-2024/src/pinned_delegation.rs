//! Pinned delegation needs neither allocation nor an implicit prelude.
#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

type Borrowed<P> = Pin<P>;

pub struct Handle<'a, F: ?core::marker::Sized> {
    inner: Borrowed<&'a mut F>,
}

impl<'a, F: ?core::marker::Sized> Handle<'a, F> {
    pub fn new(inner: Pin<&'a mut F>) -> Self {
        Self { inner }
    }

    fn project(self: Pin<&mut Self>) -> Pin<&mut F> {
        self.get_mut().inner.as_mut()
    }
}

#[ergonomics::delegate(to = inner)]
impl<F: Future + ?core::marker::Sized> Future for Handle<'_, F> {
    type Output = F::Output;

    #[delegate(project = Self::project)]
    fn poll(self: Borrowed<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

pub fn poll_borrowed<F: Future + ?core::marker::Sized>(
    future: Pin<&mut F>,
    cx: &mut Context<'_>,
) -> Poll<F::Output> {
    Pin::new(&mut Handle::new(future)).poll(cx)
}
