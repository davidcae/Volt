# VOLT

**A standalone guitar amp and effects studio for Windows x64, written in Rust.**

Start with one of 110 presets or build a rig across three parallel paths. Choose from 40 amp heads, move pedals through the chain, and blend two virtual microphones on a cabinet.

![VOLT amplifier view](docs/rig.png)

[Download VOLT 0.13.0 for Windows x64](https://github.com/davidcae/Volt/releases/download/v0.13.0/Volt-0.13.0.exe) | [Release notes](https://github.com/davidcae/Volt/releases/tag/v0.13.0)

## First sound

1. Open VOLT with your listening volume low. Select **Test pluck** to check playback without a guitar. Choose **Stop test** when you hear it.
2. Connect your guitar to an interface, select the input and output in VOLT, and switch to **Live**. Shared WASAPI is the default. ASIO requires a compatible installed x64 driver.
3. Pick a preset, then try **Amplifier > Realism** to adjust pickup loading, tube response, transformer saturation, power supply sag and speaker movement. Hold Shift while dragging a knob for finer control.

![VOLT pedalboard](docs/pedals.png)

## Explore the rig

- **Cabinet** lets you drag a microphone across the speaker, adjust its distance or load a WAV impulse response.
- **Studio** records a dry guitar take so you can compare rigs on the same performance.
- **Expression** offers optional webcam control for wah and pitch effects.
- **Tuner** checks your tuning from the Windows audio input.

The built-in models are original simulations. Artist presets are starting points inspired by particular sounds. No measured hardware captures or third-party cabinet recordings are bundled.

See the [player guide](docs/GUIDE.md) for audio troubleshooting, presets, routing and controls.

## Build from source

On Windows x64, install stable Rust with the MSVC toolchain and Visual Studio Build Tools with Desktop development with C++ and the Windows SDK. Run these commands from the repository root in PowerShell.

```powershell
cargo build --release --locked
.\target\release\volt.exe
```

To run the tests, enable a default Windows playback device for the silent audio endpoint check.

```powershell
cargo test --release --locked -- --test-threads=1
```
