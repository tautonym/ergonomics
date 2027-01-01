//! Parse a bounded batch with an authored parser and exact error type.

/// Parsed values; their ownership and lifetimes come from the chosen parser.
#[derive(ergonomics::Access)]
pub struct ParsedBatch<T> {
    #[get(deref)]
    values: Vec<T>,
}

#[ergonomics::builder]
impl<T> ParsedBatch<T> {
    /// Parse the first `take` records in order, returning the first error intact.
    ///
    /// A builder defaults `take` to the input array length. Parsing starts only
    /// at `build()`. A larger limit still visits each input at most once.
    #[builder]
    pub fn parse<'input, P, E, const N: usize>(
        records: [&'input str; N],
        mut parser: P,
        #[builder(default = N)] take: usize,
    ) -> Result<Self, E>
    where
        P: FnMut(&'input str) -> Result<T, E>,
    {
        let values = records
            .into_iter()
            .take(take)
            .map(&mut parser)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { values })
    }
}
