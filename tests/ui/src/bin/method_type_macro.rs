struct Owner;

macro_rules! output {
    () => {
        u8
    };
}

#[ergonomics::method]
fn read(_owner: &Owner) -> output!() {
    7
}

fn main() {}
