# Why a second render hid a limiter bug

Our test host asked the same VST3 plugin to render offline twice. The first time, the plugin changed all 128 sample values in our test block. The second time, it changed none.

Then we switched back to playback. The plugin let the loud impulse through. We asked for playback again and the limiter kicked in.

Same instance. Same input. The result depended on what we had asked for **one setup earlier**.

![The first offline setup and the first return to playback gave the wrong result. In PR 291 both columns match the repeated setups.](https://raw.githubusercontent.com/Talentless-Studio/nih-plug/f526f6684faf081dce37e846ac45c04d46a0baf5/mode-switch.svg)

## A plugin with an observable switch

NIH-plug ships a Safety Limiter that [deliberately passes audio through during offline rendering](https://github.com/robbert-vdh/nih-plug/blob/de421011f41a6d10fc8c7a6084e4f4dee0143683/plugins/safety_limiter/src/lib.rs#L206-L215). That gives us a way to check its mode from the outside.

We wrote a [small macOS host](https://github.com/Talentless-Studio/nih-plug/blob/f526f6684faf081dce37e846ac45c04d46a0baf5/mode_probe.rs) that loads the compiled plugin. It never opens an audio device. Each setup gets two stereo blocks of 64 frames at 48 kHz. Each channel starts with an impulse followed by 63 zeros.

The first impulse has amplitude 0.25. It stayed intact in every run. The second has amplitude 1.5, above the default threshold. When the limiter reacted, its warning signal peaked at about 0.125. When the plugin bypassed processing, the peak remained 1.5.

## The order of two operations

In [the original report](https://github.com/robbert-vdh/nih-plug/issues/71), the limiter stopped working after a render in Ableton Live. [Guramannen traced the problem](https://github.com/robbert-vdh/nih-plug/issues/71#issuecomment-7097674030) to the VST3 wrapper.

The [wrapper](https://github.com/robbert-vdh/nih-plug/blob/de421011f41a6d10fc8c7a6084e4f4dee0143683/src/wrapper/vst3/wrapper.rs#L873-L890) saved a buffer configuration using the mode it already had. Only then did it read the mode the host had just requested. On activation the plugin received the saved configuration.

That explains the second render. By then the previous request already said “offline”. A test that discarded the first run as a warm-up would have thrown away the failure.

[PR #291](https://github.com/robbert-vdh/nih-plug/pull/291) builds the configuration from the incoming request. With that change the limiter responded on the first return to playback. We ran the same host executable five times against each build. All six rows repeated each time.

## What to keep in the test

Keep one component alive. Change modes, then repeat each mode. Record the first result after the change **and** the next one.

The output tells us when this plugin bypasses processing. It cannot distinguish realtime from prefetch, because the limiter reacts to the impulse in both. A [second test](https://github.com/talentlesssghoul/nih-plug/blob/22548d5a030504ee4c3d02dde3bfb0e0fa1118d5/tests/vst3_process_mode.rs) checks the mode delivered to the plugin during initialization.

Our host calls `setupProcessing` between activations. A host that switches modes mid-run needs a different test. We haven’t reproduced the original Windows setup.

[Build both versions and compare the recorded output](https://github.com/Talentless-Studio/nih-plug/blob/f526f6684faf081dce37e846ac45c04d46a0baf5/mode-probe.md)

*Talentless Studio · 26 December 2026. AI assistance was used for the host, tests and writing.*
