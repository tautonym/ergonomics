//! A named task forwards polling through an authored safe pin projection.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct PinnedTask<'a, F: Future + ?Sized> {
    label: &'a str,
    inner: Pin<Box<F>>,
}

impl<'a, F: Future + ?Sized> PinnedTask<'a, F> {
    pub fn from_pinned(label: &'a str, inner: Pin<Box<F>>) -> Self {
        Self { label, inner }
    }

    pub fn label(&self) -> &'a str {
        self.label
    }

    fn project(self: Pin<&mut Self>) -> Pin<&mut F> {
        self.get_mut().inner.as_mut()
    }
}

#[ergonomics::delegate(to = inner)]
impl<F: Future + ?Sized> Future for PinnedTask<'_, F> {
    type Output = F::Output;

    #[delegate(project = Self::project)]
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
