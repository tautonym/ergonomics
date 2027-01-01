use ergonomics_reference::diagnostic_client::{ClientConfig, Trust};
use std::collections::BTreeMap;

fn main() {
    let config = ClientConfig::new(
        "https://private-origin.invalid",
        BTreeMap::from([("authorization".into(), "private-token".into())]),
        Trust::CustomRoot(vec![1, 2, 3]),
    );

    println!("{config:#?}");
    assert_eq!(format!("{config:?}"), format!("{:?}", config.handwritten()));
    assert_eq!(config.headers()["authorization"], "private-token");
}
