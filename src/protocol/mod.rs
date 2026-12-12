//! Runtime-independent TDX protocol framing and wire models.

pub mod frame;
pub mod standard;

#[cfg(feature = "zhb")]
pub mod zhb;

pub mod exhq;

pub use frame::{
    decode, encode, read_from, Frame, Response, FRAME_HEADER_LENGTH, MAX_FRAME_LENGTH, PREFIX,
    RESPONSE_HEADER_LENGTH, RESPONSE_MARKER, RESPONSE_PREFIX,
};
