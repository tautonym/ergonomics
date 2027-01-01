use ergonomics_reference::adoption::timeouts::adapted::{TransportIoTimeouts, TransportTimeouts};

fn main() {
    let _ = TransportTimeouts::builder()
        .io(TransportIoTimeouts::default())
        .io(TransportIoTimeouts::default());
}
