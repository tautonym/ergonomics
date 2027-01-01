use super::{Client, Failure, PublishError, Transport};

/// Read the owner-selected byte limit in a const or ordinary context.
#[ergonomics::method]
pub const fn capacity<'transport, T: Transport + ?Sized, const MAX: usize>(
    _client: &Client<'transport, T, MAX>,
) -> usize {
    MAX
}

/// Copy the original transport reference, retaining its authored owner lifetime.
#[ergonomics::method]
pub const fn transport<'transport, T: Transport + ?Sized, const MAX: usize>(
    client: &Client<'transport, T, MAX>,
) -> &'transport T {
    client.transport
}

/// Borrow the stored receipt for the receiver borrow, independently of its transport.
#[ergonomics::method]
pub fn latest<'client, 'transport, T: Transport + ?Sized, const MAX: usize>(
    client: &'client Client<'transport, T, MAX>,
) -> Option<&'client T::Receipt> {
    client.latest.as_ref()
}

/// Consume the client and recover its original, still-borrowed transport.
#[ergonomics::method]
pub fn into_transport<'transport, T: Transport + ?Sized, const MAX: usize>(
    client: Client<'transport, T, MAX>,
) -> &'transport T {
    client.transport
}

/// Validate the request length before entering the transport.
///
/// Both size rejection and transport failure recover the exact original request.
/// Success drops that request normally and returns the transport's receipt.
#[ergonomics::method]
pub async fn publish<'transport, T: Transport + ?Sized, const MAX: usize, Request: AsRef<[u8]>>(
    client: &Client<'transport, T, MAX>,
    request: Request,
) -> Result<T::Receipt, PublishError<Request, T::Error>> {
    let payload = request.as_ref();
    let length = payload.len();
    if length > MAX {
        return Err(PublishError {
            request,
            failure: Failure::TooLarge { length, limit: MAX },
        });
    }
    let result = client.transport.send(payload).await;
    result.map_err(|cause| PublishError {
        request,
        failure: Failure::Transport(cause),
    })
}

/// Store and borrow a receipt only after a successful transport completion.
#[ergonomics::method]
pub async fn publish_and_remember<
    'client,
    'transport,
    T: Transport + ?Sized,
    const MAX: usize,
    Request: AsRef<[u8]>,
>(
    client: &'client mut Client<'transport, T, MAX>,
    request: Request,
) -> Result<&'client T::Receipt, PublishError<Request, T::Error>> {
    let receipt = publish(client, request).await?;
    Ok(client.latest.insert(receipt))
}

/// Encode once when first polled, then run the same size and transport policy.
///
/// Failure recovers the encoded request. An encoder's consumed input or earlier
/// effects are not rolled back. Input, Request, and Encode remain method generics.
#[ergonomics::method]
pub async fn publish_encoded<
    'transport,
    T: Transport + ?Sized,
    const MAX: usize,
    Input,
    Request,
    Encode,
>(
    client: &Client<'transport, T, MAX>,
    input: Input,
    encode: Encode,
) -> Result<T::Receipt, PublishError<Request, T::Error>>
where
    Request: AsRef<[u8]>,
    Encode: FnOnce(Input) -> Request,
{
    publish(client, encode(input)).await
}

/// Move the client into one delivery while its transport remains externally owned.
#[ergonomics::method]
pub async fn publish_once<
    'transport,
    T: Transport + ?Sized,
    const MAX: usize,
    Request: AsRef<[u8]>,
>(
    client: Client<'transport, T, MAX>,
    request: Request,
) -> Result<T::Receipt, PublishError<Request, T::Error>> {
    publish(&client, request).await
}
