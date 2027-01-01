use std::time::Duration;

use ergonomics_reference::adoption::timeouts::adapted::TransportIoTimeouts;

fn main() {
    let _ = TransportIoTimeouts::builder()
        .connect(Duration::from_millis(100))
        .handshake(Duration::from_secs(2))
        .read(Duration::from_secs(2))
        .build();
}
