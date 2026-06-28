//! PIO backend boundary.

pub mod blocking;
#[cfg(feature = "dma")]
pub mod dma;
#[cfg(any(test, all(feature = "rp2040-embassy", target_os = "none")))]
pub(crate) mod word_stream;
