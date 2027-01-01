struct Option<T>(core::option::Option<T>);

impl<T> Option<T> {
    fn as_ref(&self) -> core::option::Option<&T> {
        panic!("lookalike as_ref must not be called")
    }

    fn as_deref(&self) -> core::option::Option<&T::Target>
    where
        T: core::ops::Deref,
    {
        panic!("lookalike as_deref must not be called")
    }
}

impl<T> core::ops::Deref for Option<T> {
    type Target = core::option::Option<T>;
    fn deref(&self) -> &Self::Target {
        panic!("lookalike coercion must not be called")
    }
}

#[derive(ergonomics::Access)]
struct Record {
    #[get(option_ref)]
    borrowed: Option<u8>,
    #[get(option_deref)]
    viewed: Option<String>,
}

fn main() {}
