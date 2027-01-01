trait Read<'call> {}
trait Encode<U> {}
struct Owner<T>(T);

#[ergonomics::method]
fn apply<T, U>(_owner: &Owner<T>, _value: U)
where
    for<'call> T: Read<'call> + Encode<U>,
{
}

fn main() {}
