//! Selected summaries retain their contract across real feature combinations.

pub struct State {
    pub count: usize,
    pub ready: bool,
}

pub struct View {
    pub count: usize,
    pub ready: bool,
}

pub fn summarize(state: &State) -> View {
    View {
        count: state.count,
        ready: state.ready,
    }
}

#[derive(ease::Debug)]
#[debug(explicit, non_exhaustive)]
pub struct Config {
    #[debug(summary = summarize, flatten(count, ready))]
    pub state: State,
    #[cfg(feature = "telemetry")]
    #[debug(show, rename = "trace")]
    pub telemetry: bool,
    #[cfg(not(feature = "telemetry"))]
    #[debug(show, rename = "trace")]
    pub fallback: bool,
    #[cfg_attr(feature = "compression", debug(show, rename = "packed"))]
    #[cfg_attr(not(feature = "compression"), debug(skip))]
    pub compression: u8,
}

pub fn config() -> Config {
    Config {
        state: State {
            count: 2,
            ready: true,
        },
        #[cfg(feature = "telemetry")]
        telemetry: true,
        #[cfg(not(feature = "telemetry"))]
        fallback: false,
        compression: 7,
    }
}

#[derive(ease::Debug)]
#[cfg_attr(feature = "compression", debug(non_exhaustive))]
pub enum Shape {
    Unit,
    #[cfg(feature = "compression")]
    Named {
        #[debug(rename = "count")]
        value: u8,
    },
}
