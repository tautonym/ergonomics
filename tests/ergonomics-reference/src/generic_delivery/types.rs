/// The client enforces its length limit; the transport chooses its error type.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure<E> {
    /// The encoded request was rejected before transport work.
    TooLarge {
        /// Observed encoded payload length.
        length: usize,
        /// Inclusive owner-selected maximum length.
        limit: usize,
    },
    /// The transport's unchanged error value.
    Transport(E),
}

/// A rejected request and its exact validation or transport failure.
///
/// Debug is conditional on the request and error. Construction and recovery
/// require neither Debug nor Clone, and errors may contain borrowed data.
#[derive(Debug)]
pub struct PublishError<Request, Error> {
    pub(super) request: Request,
    pub(super) failure: Failure<Error>,
}

impl<Request, Error> PublishError<Request, Error> {
    /// Borrow the original request without copying its bytes.
    pub fn request(&self) -> &Request {
        &self.request
    }

    /// Inspect the selected failure while retaining ownership of the request.
    pub fn failure(&self) -> &Failure<Error> {
        &self.failure
    }

    /// Recover the exact original request and selected failure.
    pub fn into_parts(self) -> (Request, Failure<Error>) {
        (self.request, self.failure)
    }
}
