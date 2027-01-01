struct Holder<'data, T: ?Sized + 'data, const N: usize> {
    value: &'data T,
    bytes: [u8; N],
}

#[ergonomics::method]
fn decorated<'view, 'data, U, T: ?Sized + 'data, const M: usize, const N: usize>(
    holder: &'view Holder<'data, T, N>,
    value: U,
) -> impl Iterator<Item = (U, &'data T, [u8; M])> + 'view
where
    U: 'view,
    'data: 'view,
{
    std::iter::once((value, holder.value, [holder.bytes[0]; M]))
}

struct NoTraits(u8);

#[test]
fn owner_and_operation_generic_parameters_preserve_their_original_union() {
    let text = String::from("borrowed");
    let holder = Holder {
        value: text.as_str(),
        bytes: [3; 2],
    };
    let (value, borrowed, bytes) = holder
        .decorated::<NoTraits, 4>(NoTraits(11))
        .next()
        .unwrap();
    assert_eq!(value.0, 11);
    assert!(std::ptr::eq(borrowed, text.as_str()));
    assert_eq!(bytes, [3; 4]);
    let direct = decorated::<u16, str, 3, 2>(&holder, 17).next().unwrap();
    assert_eq!(direct, (17, "borrowed", [3; 3]));
}

#[ergonomics::method]
fn into_view<'data, T: ?Sized + 'data, const N: usize>(
    holder: Holder<'data, T, N>,
) -> impl Iterator<Item = &'data T> + 'data {
    std::iter::once(holder.value)
}

#[test]
fn a_consumed_borrowed_owner_retains_its_authored_data_lifetime() {
    let text = String::from("original");
    let mut output = Holder {
        value: text.as_str(),
        bytes: [0; 1],
    }
    .into_view();
    assert!(std::ptr::eq(output.next().unwrap(), text.as_str()));
    assert!(output.next().is_none());
}

struct Selector;

fn identity(value: &str) -> &str {
    value
}

#[ergonomics::method]
fn selected(_selector: &Selector) -> impl for<'a> Fn(&'a str) -> &'a str + Copy {
    identity
}

#[test]
fn higher_ranked_returned_callables_keep_each_argument_lifetime() {
    let selector = Selector;
    let selected = selector.selected();
    let copied = selected;
    let first = String::from("first");
    let second = String::from("second");
    assert!(std::ptr::eq(selected(&first), first.as_str()));
    assert!(std::ptr::eq(copied(&second), second.as_str()));
}

struct Token(u8);

#[ergonomics::method]
const fn copied(token: &Token) -> impl Copy {
    token.0
}

const FREE_SIZE: usize = {
    let token = Token(7);
    std::mem::size_of_val(&copied(&token))
};
const METHOD_SIZE: usize = {
    let token = Token(7);
    std::mem::size_of_val(&token.copied())
};

#[test]
fn native_const_opaque_returns_remain_const_for_both_call_forms() {
    assert_eq!(FREE_SIZE, 1);
    assert_eq!(METHOD_SIZE, FREE_SIZE);
    let token = Token(9);
    let value = token.copied();
    let another = value;
    assert_eq!(
        std::mem::size_of_val(&value),
        std::mem::size_of_val(&another)
    );
}
