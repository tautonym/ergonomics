struct Owner;
struct NotClone;

#[ergonomics::method]
async fn retain<T>(owner: &Owner, value: T) -> T
where
    T: Clone,
{
    let _ = owner;
    value.clone()
}

fn main() {
    let future = Owner.retain(NotClone);
    drop(future);
}
