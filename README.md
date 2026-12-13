# oxideav

This crate exposes the [OxideAV](https://github.com/OxideAV/oxideav-workspace)
core types, pipeline and source APIs, plus helpers for opening decoders
and encoders. Applications choose which media backends to register.

## Usage

### Facade alone

Add the facade to use the framework types or supply your own backends.

```toml
[dependencies]
oxideav = "0.0.6"
```

```rust
use oxideav::{RuntimeContext, core::CodecId};

fn main() {
    let ctx = RuntimeContext::new();
    assert!(!ctx.codecs.has_decoder(&CodecId::new("png")));
}
```

### Register a PNG decoder

Enable the `png` feature of `oxideav-meta` and register it before opening
the decoder.

```toml
[dependencies]
oxideav = "0.0.6"
oxideav-meta = { version = "0.0", default-features = false, features = ["png"] }
```

```rust
use oxideav::core::{CodecId, CodecParameters, Result};
use oxideav::{RuntimeContext, open_decoder};

fn main() -> Result<()> {
    let mut ctx = RuntimeContext::new();
    oxideav_meta::register_all(&mut ctx);

    let params = CodecParameters::video(CodecId::new("png"));
    let decoder = open_decoder(&ctx, &params)?;
    assert_eq!(decoder.codec_id(), &params.codec_id);
    Ok(())
}
```

For broader support, select a preset such as `audio`, `video` or `image`
in place of `png`. The `pure-rust` preset omits hardware acceleration.
To enable the default presets, use `oxideav-meta = "0.0"`.

## Decoder and encoder threads

`oxideav::open_decoder` and `oxideav::open_encoder` pass an automatic
thread budget to the selected backend. Codecs built directly with a
registry or factory start with one worker. Call
`decoder.set_execution_context(&oxideav::ExecutionContext::auto())`
before the first packet to enable parallel decoding where supported.
Use `ExecutionContext::with_threads(n)` to cap the budget or
`ExecutionContext::serial()` for one worker.

## Stream parameters

Frames carry media data and timestamps. Read width, height, pixel
format, sample format, rate and channel layout from the stream's
`CodecParameters`.

A container may omit the pixel layout or report coded dimensions before
cropping. `oxideav::StreamDecoder` merges the decoder's output parameters
with the container metadata and tracks changes during playback.

See the [StreamDecoder example](https://docs.rs/oxideav/latest/oxideav/struct.StreamDecoder.html)
for a decode loop that handles buffered frames and end of input.

### Mid-stream changes

A decoder announces a mid-stream change of its output shape through its
generation counter and — if it emits it — the in-band
`Frame::StreamParams` event, returned right before the first frame of
the new shape. `StreamDecoder` follows both and reports each change
once.

| Pull | Returns the event? | Where the change is flagged |
|---|---|---|
| `receive_frame()` | never — media frames only | `params_changed()` on the first frame of the new shape |
| `receive_frame_or_event()` (opt-in) | yes, as-is, in position | `params_changed()` on the event (on the first new-shape frame for a decoder that emits none) |

`params_generation()` counts the changes, so a consumer holding frames
in a queue can compare two values instead of tracking every pull.
A decoder used directly (`oxideav::open_decoder`) returns its events
from `receive_frame` — skip them with `frame.is_stream_params()` where
only media is wanted; an encoder handed one returns
`Error::Unsupported` unless it can re-configure.

## License

[MIT](https://opensource.org/license/mit/)
