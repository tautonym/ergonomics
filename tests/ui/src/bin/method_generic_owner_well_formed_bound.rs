struct Sequence<T: Iterator>(T);

#[ergonomics::method]
fn next<T, U>(owner: &mut Sequence<T>) -> Option<U>
where
    T: Iterator<Item = U>,
{
    owner.0.next()
}

fn main() {}
