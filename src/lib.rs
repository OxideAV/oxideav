//! Media helpers over [`oxideav_core`] and [`oxideav_pipeline`].
//!
//! [`RuntimeContext::new`] starts with empty registries. Applications
//! select backends with [`oxideav-meta`](https://crates.io/crates/oxideav-meta)
//! and call `oxideav_meta::register_all(&mut ctx)`, or use individual
//! codec and container registrars. The [README](https://github.com/OxideAV/oxideav#usage)
//! has complete dependency declarations for both the facade alone
//! and a minimal PNG build.
//!
//! # Decoder and encoder threads
//!
//! [`open_decoder`] and [`open_encoder`] select a registered backend and
//! apply [`ExecutionContext::auto`]. For a fixed budget, pass
//! [`ExecutionContext::with_threads`] or [`ExecutionContext::serial`]
//! to [`open_decoder_with`] or [`open_encoder_with`]. A decoder obtained
//! directly from the registry starts on one worker. Call
//! [`core::Decoder::set_execution_context`] before the first packet to
//! enable parallel decoding on a backend that supports it.
//!
//! # Stream parameters
//!
//! [`StreamDecoder`] merges the decoder's reported output format with
//! the container metadata. Read the current [`core::CodecParameters`]
//! from [`StreamDecoder::stream_params`] after each frame. Check
//! [`StreamDecoder::params_changed`] to decide when to reconfigure a
//! renderer or encoder.
//!
//! [`StreamDecoder::receive_frame`] consumes any
//! [`core::Frame::StreamParams`] event and reports the change on the next
//! media frame. [`StreamDecoder::receive_frame_or_event`] also returns
//! the event itself. When using [`open_decoder`] directly,
//! [`core::Frame::is_stream_params`] identifies these events.

// Test the published usage examples verbatim, including both registry states.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod stream;

pub use stream::StreamDecoder;

pub use oxideav_core as core;
pub use oxideav_core::{ExecutionContext, RuntimeContext};
pub use oxideav_pipeline as pipeline;
pub use oxideav_source as source;

/// Back-compat alias — historically the aggregator exposed `Registries`
/// (codecs + containers). The unified context now lives in
/// `oxideav-core` and bundles all four registries (codec / container /
/// source / filter), so consumers should prefer [`RuntimeContext`]
/// directly. The alias keeps existing call sites (`reg.codecs`,
/// `reg.containers`) compiling unchanged.
pub type Registries = RuntimeContext;

use oxideav_core::{CodecParameters, Decoder, Encoder, Result};
use oxideav_pipeline::CodecPreferences;

/// Build the preferred decoder for `params` from `ctx`'s codec
/// registry (the same choice as [`pipeline::make_decoder`]: highest
/// priority implementation first, falling back to the next one when a
/// factory refuses), with an [`ExecutionContext::auto`] thread budget
/// already announced.
pub fn open_decoder(ctx: &RuntimeContext, params: &CodecParameters) -> Result<Box<dyn Decoder>> {
    open_decoder_with(
        ctx,
        params,
        &CodecPreferences::default(),
        &ExecutionContext::auto(),
    )
}

/// [`open_decoder`] under explicit codec preferences (e.g.
/// `no_hardware`) and thread budget.
pub fn open_decoder_with(
    ctx: &RuntimeContext,
    params: &CodecParameters,
    prefs: &CodecPreferences,
    budget: &ExecutionContext,
) -> Result<Box<dyn Decoder>> {
    let mut decoder = oxideav_pipeline::make_decoder_with(&ctx.codecs, params, prefs)?;
    decoder.set_execution_context(budget);
    Ok(decoder)
}

/// Build the preferred encoder for `params` from `ctx`'s codec
/// registry, with an [`ExecutionContext::auto`] thread budget already
/// announced.
pub fn open_encoder(ctx: &RuntimeContext, params: &CodecParameters) -> Result<Box<dyn Encoder>> {
    open_encoder_with(
        ctx,
        params,
        &CodecPreferences::default(),
        &ExecutionContext::auto(),
    )
}

/// [`open_encoder`] under explicit codec preferences and thread
/// budget.
pub fn open_encoder_with(
    ctx: &RuntimeContext,
    params: &CodecParameters,
    prefs: &CodecPreferences,
    budget: &ExecutionContext,
) -> Result<Box<dyn Encoder>> {
    let mut encoder = oxideav_pipeline::make_encoder_with(&ctx.codecs, params, prefs)?;
    encoder.set_execution_context(budget);
    Ok(encoder)
}
