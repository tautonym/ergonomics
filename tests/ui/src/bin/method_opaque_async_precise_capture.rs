struct Owner;

#[ergonomics::method]
async fn copied(_owner: &Owner) -> Option<impl Copy + use<>> {
    std::future::ready(()).await;
    Some(7_u8)
}

fn main() {}
