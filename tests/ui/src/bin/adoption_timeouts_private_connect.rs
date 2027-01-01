use std::time::Duration;

use ergonomics_reference::adoption::timeouts::adapted::TransportIoTimeouts;

fn main() {
    let mut timeouts = TransportIoTimeouts::default();
    timeouts.connect = Duration::ZERO;
}
