#![deny(warnings)]
#![forbid(unsafe_code)]

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::Wake;

use ergonomics_reference::async_delivery::{
    publish, publish_and_remember, publish_once, Controller, Event, Producer, PublishError,
    Receipt, Snapshot, TransportError,
};

#[path = "async_delivery/lifecycle.rs"]
mod lifecycle;
#[path = "async_delivery/parity.rs"]
mod parity;
#[path = "async_delivery/receivers.rs"]
mod receivers;
#[path = "async_delivery/support.rs"]
mod support;

use support::{accept, event, poll, reject, rejection, WakeCount};
