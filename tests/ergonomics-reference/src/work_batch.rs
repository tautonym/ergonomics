//! A named batch exposes standard iterator traits through selected methods.

#[derive(ergonomics::Access)]
pub struct WorkBatch<T> {
    #[get(deref)]
    label: String,
    entries: std::vec::IntoIter<T>,
}

impl<T> WorkBatch<T> {
    pub fn new(label: impl Into<String>, entries: Vec<T>) -> Self {
        Self {
            label: label.into(),
            entries: entries.into_iter(),
        }
    }
}

#[ergonomics::delegate(to = entries)]
impl<T> Iterator for WorkBatch<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item>;

    fn nth(&mut self, n: usize) -> Option<Self::Item>;

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.entries.len();
        (remaining, Some(remaining))
    }
}

#[ergonomics::delegate(to = entries)]
impl<T> DoubleEndedIterator for WorkBatch<T> {
    fn next_back(&mut self) -> Option<Self::Item>;
}

#[ergonomics::delegate(to = entries)]
impl<T> ExactSizeIterator for WorkBatch<T> {
    fn len(&self) -> usize;
}

impl<T> std::iter::FusedIterator for WorkBatch<T> {}
