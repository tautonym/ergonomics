//! The same trait group supports Rust 2024 receivers and lifetime relationships.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[ergonomics::extension(pub BorrowedRowsExt)]
impl<'item> [&'item str] {
    fn matching(&self, wanted: &str) -> Option<&'item str> {
        self.iter().copied().find(|value| *value == wanted)
    }

    fn visit<'rows, H>(&'rows self, mut handler: H) -> usize
    where
        'item: 'rows,
        H: FnMut(&'rows &'item str),
    {
        let mut count = 0;
        for row in self {
            handler(row);
            count += 1;
        }
        count
    }
}

#[ergonomics::extension(pub ArrayExt)]
impl<T, const N: usize> [T; N] {
    fn leading(self) -> Option<T> {
        self.into_iter().next()
    }
}

pub fn exercise() -> bool {
    let rows = ["first", "second"];
    let selected = rows.as_slice().matching("second");
    let mut bytes = 0;
    let visited = rows.as_slice().visit(|row| bytes += row.len());
    selected == Some("second") && visited == 2 && bytes == 11 && rows.leading() == Some("first")
}
