#![no_std]

pub mod access_optional;
pub mod access_tuple;
pub mod checked_with;
pub mod const_access;
pub mod constructor_aliases;
pub mod constructor_builder_inputs;
pub mod debug;
pub mod debug_adoption;
pub mod debug_formatting;
pub mod debug_policies;
pub mod debug_presentation;
pub mod debug_variant_literals;
pub mod delegation;
pub mod enum_catalog;
pub mod enum_codes;
pub mod ergonomic_batch;
pub mod error_conversions;
pub mod extensions;
pub mod extensions_async;
pub mod forwarding;
pub mod function_builder_inputs;
pub mod generic_constructors;
pub mod method_builder_inputs;
pub mod method_builders;
pub mod methods;
pub mod methods_async;
pub mod methods_generic;
pub mod opaque_outputs;
pub mod owner_checked_with;
pub mod patch_lookup;
pub mod patches;
pub mod pinned_delegation;
pub mod record_validation;
pub mod shared_defaults;
pub mod trait_delegation;
pub mod validated;

#[derive(ease::Access, ease::Builder, ease::With)]
pub struct Request<'a> {
    #[get(deref)]
    #[into]
    name: &'a str,
    #[builder(default = 3)]
    #[get(copy)]
    #[with]
    attempts: u8,
    #[get]
    label: Option<&'a str>,
}

pub fn make_request(name: &str) -> Request<'_> {
    Request::builder()
        .name(name)
        .maybe_label(None)
        .build()
        .with_attempts(4)
}

pub fn inspect<'a>(request: &Request<'a>) -> (&'a str, u8, bool) {
    (request.name, request.attempts(), request.label().is_some())
}

pub fn borrowed_name<'a>(request: &'a Request<'_>) -> &'a str {
    request.name()
}

pub fn owned_name<'a>(request: Request<'a>) -> &'a str {
    request.into_name()
}

#[ease::builder]
pub fn describe<'a>(name: &'a str, #[builder(default = 3)] attempts: u8) -> (&'a str, u8) {
    (name, attempts)
}

pub fn named_description(name: &str) -> (&str, u8) {
    describe_builder().name(name).call()
}

#[derive(ease::Variants)]
pub enum Response<'a> {
    #[variant(is, as_ref, try_into, name = found)]
    Present(Request<'a>),
    #[variant(is, try_into)]
    Missing,
}

pub fn inspect_response<'r, 'a>(response: &'r Response<'a>) -> Option<&'r Request<'a>> {
    response.as_found()
}

pub fn extract_response<'a>(response: Response<'a>) -> Result<Request<'a>, Response<'a>> {
    response.try_into_found()
}

#[derive(ease::Display)]
#[display("{type}/{count:04x}")]
pub struct Description<'a> {
    pub r#type: &'a str,
    pub count: u16,
}

#[derive(Debug, ease::Error)]
#[error("invalid code {0}")]
pub struct CodeError(pub u16);

#[derive(Debug, ease::Error)]
pub enum ResponseError<'a> {
    #[error("request {request}: {cause}")]
    Request {
        request: &'a str,
        #[source(deref)]
        cause: &'a CodeError,
    },
    #[error(transparent)]
    Code(#[from] CodeError),
}

pub fn wrap_code<'a>(code: u16) -> ResponseError<'a> {
    CodeError(code).into()
}

pub fn write_description(
    writer: &mut impl core::fmt::Write,
    description: &Description<'_>,
) -> core::fmt::Result {
    write!(writer, "{description}")
}

#[derive(ease::Value, ease::Display)]
#[value(
    try_from = Self::new,
    from_str = Self::parse,
    error = CodeError,
    as_ref,
    into_inner,
)]
#[display(transparent)]
pub struct StatusCode(u16);

impl StatusCode {
    pub fn new(value: u16) -> Result<Self, CodeError> {
        if (100..=599).contains(&value) {
            Ok(Self(value))
        } else {
            Err(CodeError(value))
        }
    }

    pub fn parse(value: &str) -> Result<Self, CodeError> {
        Self::new(value.parse().map_err(|_| CodeError(0))?)
    }
}

#[derive(ease::Value)]
#[value(from, as_ref(deref), into_inner)]
pub struct NameView<'a>(&'a str);

pub fn checked_status(value: &str) -> Result<StatusCode, CodeError> {
    value.parse()
}

pub fn status_number(value: StatusCode) -> u16 {
    value.into_inner()
}

pub fn name_view<'a>(value: &'a NameView<'_>) -> &'a str {
    value.as_ref()
}

pub struct CheckedRequest<'a, T: ?Sized, const N: usize> {
    context: &'a T,
    bytes: &'a [u8; N],
    status: StatusCode,
}

#[ease::builder]
impl<'a, T: ?Sized, const N: usize> CheckedRequest<'a, T, N> {
    const DEFAULT_STATUS: u16 = 200;

    #[builder]
    pub fn checked(
        context: &'a T,
        payload: &'a [u8; N],
        #[builder(default = Self::DEFAULT_STATUS)] status: u16,
    ) -> Result<Self, CodeError> {
        Ok(Self {
            context,
            bytes: payload,
            status: status.try_into()?,
        })
    }
}

pub fn checked_request<'a, T: ?Sized, const N: usize>(
    context: &'a T,
    payload: &'a [u8; N],
) -> Result<CheckedRequest<'a, T, N>, CodeError> {
    CheckedRequest::builder()
        .context(context)
        .payload(payload)
        .build()
}

pub fn inspect_checked_request<'a, T: ?Sized, const N: usize>(
    request: &CheckedRequest<'a, T, N>,
) -> (&'a T, &'a [u8; N], u16) {
    (request.context, request.bytes, *request.status.as_ref())
}

#[derive(ease::Clone, ease::Copy)]
pub struct BorrowedHandle<'a, T: ?Sized> {
    pub value: &'a T,
    pub sequence: u64,
}

pub fn clone_borrowed_handle<'a, T: ?Sized>(
    handle: &BorrowedHandle<'a, T>,
) -> BorrowedHandle<'a, T> {
    core::clone::Clone::clone(handle)
}

pub fn copy_borrowed_handle<'a, T: ?Sized>(
    handle: BorrowedHandle<'a, T>,
) -> (BorrowedHandle<'a, T>, BorrowedHandle<'a, T>) {
    (handle, handle)
}

#[derive(ease::Clone)]
#[clone(bound(T: core::clone::Clone))]
pub struct ExplicitlyCloneable<T>(pub T);

pub fn clone_explicit<T: core::clone::Clone>(
    value: &ExplicitlyCloneable<T>,
) -> ExplicitlyCloneable<T> {
    core::clone::Clone::clone(value)
}

#[derive(ease::PartialEq, ease::Eq, ease::Hash)]
pub struct NamedKey<'a, Tag> {
    pub name: &'a str,
    pub tag: core::marker::PhantomData<Tag>,
}

pub fn equal_names<Tag>(left: &NamedKey<'_, Tag>, right: &NamedKey<'_, Tag>) -> bool {
    left == right
}

pub fn hash_name<Tag, H: core::hash::Hasher>(key: &NamedKey<'_, Tag>, state: &mut H) {
    core::hash::Hash::hash(key, state);
}

#[derive(ease::PartialEq, ease::Eq, ease::PartialOrd, ease::Ord)]
#[partial_ord(bound(&'a T: core::cmp::PartialOrd))]
#[ord(bound(&'a T: core::cmp::Ord))]
pub struct SortedView<'a, T: ?Sized> {
    pub value: &'a T,
    pub sequence: u64,
}

pub fn compare_sorted_views<'a, T: core::cmp::Ord + ?Sized>(
    left: &SortedView<'a, T>,
    right: &SortedView<'a, T>,
) -> core::cmp::Ordering {
    core::cmp::Ord::cmp(left, right)
}

#[derive(ease::Default, ease::With)]
pub struct DefaultOptions {
    #[default(3)]
    #[with]
    pub attempts: u8,
}

#[derive(ease::Builder)]
pub struct DefaultRequest<'a> {
    pub name: &'a str,
    #[builder(default)]
    pub options: DefaultOptions,
}

pub fn default_request(name: &str) -> DefaultRequest<'_> {
    DefaultRequest::builder().name(name).build()
}

pub fn request_with_default_options(name: &str, attempts: u8) -> DefaultRequest<'_> {
    DefaultRequest::builder()
        .name(name)
        .options(DefaultOptions::default().with_attempts(attempts))
        .build()
}

#[deny(warnings)]
pub mod private_bound_policies;
