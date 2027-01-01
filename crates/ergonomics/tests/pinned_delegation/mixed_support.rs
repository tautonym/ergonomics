use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::task::{Context, Poll};

type Item = Result<Box<[u8]>, Box<[u8]>>;

pub(super) trait Body {
    type Data;
    type Error;
    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Self::Data, Self::Error>>>;
    fn is_end_stream(&self) -> bool;
}

pub(super) struct Source {
    frames: RefCell<VecDeque<Item>>,
    wait: Cell<bool>,
    calls: Cell<usize>,
    _pin: PhantomPinned,
}

impl Source {
    pub(super) fn new(frames: impl IntoIterator<Item = Item>) -> Self {
        Self {
            frames: RefCell::new(frames.into_iter().collect()),
            wait: Cell::new(true),
            calls: Cell::new(0),
            _pin: PhantomPinned,
        }
    }
    pub(super) fn calls(&self) -> usize {
        self.calls.get()
    }
}

impl Body for Source {
    type Data = Box<[u8]>;
    type Error = Box<[u8]>;

    fn poll_frame(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Item>> {
        let source = self.as_ref().get_ref();
        source.calls.set(source.calls.get() + 1);
        if source.wait.replace(false) {
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(source.frames.borrow_mut().pop_front())
        }
    }

    fn is_end_stream(&self) -> bool {
        self.frames.borrow().is_empty()
    }
}

pub(super) trait Stream {
    type Item;
    type Failure;
    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Self::Item, Self::Failure>>>;
    fn is_end_stream(&self) -> bool;
    fn local(&self) -> usize;
    fn default_label(&self) -> &'static str {
        "stream"
    }
}

pub(super) struct Handle<B: ?Sized> {
    pub(super) inner: Pin<Box<B>>,
    pub(super) projections: usize,
}

impl<B: ?Sized> Handle<B> {
    fn project(self: Pin<&mut Self>) -> Pin<&mut B> {
        let owner = self.get_mut();
        owner.projections += 1;
        owner.inner.as_mut()
    }
}

#[ergonomics::delegate(to = inner)]
impl<B: Body + ?Sized> Stream for Handle<B> {
    type Item = B::Data;
    type Failure = B::Error;

    #[delegate(method = poll_frame, project = Self::project)]
    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Self::Item, Self::Failure>>>;

    fn is_end_stream(&self) -> bool;

    fn local(&self) -> usize {
        self.projections
    }
}
