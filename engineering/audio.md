# One limiter, five ways to split a buffer

A limiter with look-ahead needs samples from the future to decide how much to attenuate the present. A host is free to end a block just before a peak. What happens if an implementation accidentally resets its envelope at that boundary?

The output can change even when the source, settings and sample rate stay the same. Here is a way to catch the error without listening to hundreds of exports.

## Establish a reference

In [Pult](https://github.com/Talentless-Studio/pult/tree/v0.1.0), we generate a two-second input at 48 kHz. We process it once as a single block. For every comparison we prepare a fresh instance with the same settings. That last step matters. Reusing an instance would also test whatever state the previous run left behind.

## Move the boundaries

| Block pattern | Why include it |
| --- | --- |
| 1 sample | Exercises state transitions on every call |
| 64 samples | A short, regular callback |
| 480 samples | Exactly 10 ms at 48 kHz |
| 4096 samples | Long chunks with a shorter final block |
| Varying sizes from 1 to 700 | Breaks alignment with a fixed processing cadence |

[The harness](https://github.com/Talentless-Studio/pult/blob/v0.1.0/testkit/src/lib.rs#L251-L268) seeds the variable schedule with 99. A failure can be repeated. For this module the assertion compares every output sample with its counterpart in the single-pass reference.

## Run one test

On macOS with Rust and Cargo, run the test from the root of the v0.1.0 checkout.

```sh
cargo test --locked -p pult-limiter --test standard block_size_does_not_matter
```

[The limiter suite](https://github.com/Talentless-Studio/pult/blob/v0.1.0/modules/limiter/tests/standard.rs) tries default, neutral and active settings in mono and stereo. The active case drives the input by 12 dB with a ceiling of −1 dB. The test passed in our macOS workspace run.

## What still needs a host

Equal samples in this test say nothing about the callback sequence a plugin host uses when switching from live playback to offline rendering. We track that problem separately in our [NIH-plug patch](https://github.com/Talentless-Studio/nih-plug/tree/v0.1.0). It exposes the process mode on the current call.

A useful host report records the format, host version, whether initialization ran again and what the first offline block observed. No audio recording is needed. If your host has a particularly awkward sequence of block sizes, [share the numbers](https://github.com/Talentless-Studio/pult/issues).
