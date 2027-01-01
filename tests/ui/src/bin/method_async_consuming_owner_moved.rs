struct Owner(String);

#[ergonomics::method]
async fn finish(owner: Owner) -> String {
    std::future::pending::<()>().await;
    owner.0
}

fn main() {
    let owner = Owner(String::from("moved"));
    let future = owner.finish();
    drop(owner);
    drop(future);
}
