use ergonomics_reference::transport::Endpoint;

fn main() {
    let mut endpoint: Endpoint = "127.0.0.1:7000".parse().unwrap();
    endpoint.0 = "127.0.0.1:0".parse().unwrap();
}
