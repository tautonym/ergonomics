trait Encode<U> {
    fn encode(&self, value: U) -> usize;
}

struct Codec;

impl Encode<u8> for Codec {
    fn encode(&self, value: u8) -> usize {
        value as usize
    }
}

struct Client<T>(T);

#[ergonomics::method]
fn encode<T: Encode<U>, U>(client: &Client<T>, value: U) -> usize {
    client.0.encode(value)
}

fn main() {
    let _ = Client(Codec).encode::<&str>("unsupported");
}
