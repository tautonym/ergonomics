#[derive(ease::Clone, ease::Debug, ease::Access)]
#[debug(explicit)]
pub struct Packet<
    #[cfg(feature = "telemetry")] 'a,
    T,
    #[cfg(feature = "compression")] U,
    #[cfg(feature = "compression")] const N: usize,
> {
    #[get(copy)]
    #[debug(show)]
    pub id: u8,
    #[cfg(feature = "telemetry")]
    #[get(copy)]
    #[debug(show)]
    pub label: &'a str,
    #[cfg(feature = "compression")]
    #[get]
    #[debug(show)]
    pub bytes: [U; N],
    #[debug(skip)]
    pub marker: core::marker::PhantomData<fn() -> T>,
}

#[derive(ease::Access)]
pub struct Borrowed<#[cfg(feature = "telemetry")] 'a> {
    #[cfg(feature = "telemetry")]
    #[get(copy)]
    pub selected: &'a str,
    #[cfg(not(feature = "telemetry"))]
    #[get(copy)]
    pub selected: &'static str,
}
