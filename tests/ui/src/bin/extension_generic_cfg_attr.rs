#[ergonomics::extension(pub ValuesExt)]
impl<#[cfg_attr(all(), allow(dead_code))] T> Vec<T> {
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
