use ergonomics_reference::consumer::{Delivery, Offset};

fn main() {
    let delivery = {
        let payload = vec![1, 2, 3];
        Delivery::builder()
            .offset(Offset::from(0))
            .payload(payload.as_slice())
            .build()
            .unwrap()
    };
    let _ = delivery.payload();
}
