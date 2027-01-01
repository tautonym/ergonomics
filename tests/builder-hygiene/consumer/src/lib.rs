#![deny(warnings)]
#![forbid(unsafe_code)]

macro_rules! model {
    ([$($first:tt)*] [$($second:tt)*]) => {
        #[derive(ergonomics::Builder)]
        pub struct Model<T>
        where
            T: first::Shape + second::Shape,
            $($first)*: Sized,
        {
            pub first: $($first)*,
            pub second: $($second)*,
        }
    };
}

first::with_first!(second::with_second, model);

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
