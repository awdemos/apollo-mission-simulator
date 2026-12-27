# Apollo Mission Simulator

<!-- product-intro-video -->
<a href="https://github.com/awdemos/apollo-mission-simulator/releases/download/intro-video/awdemos-apollo-mission-simulator-intro.mp4?v=3"><img src="https://github.com/awdemos/apollo-mission-simulator/releases/download/intro-video/awdemos-apollo-mission-simulator-preview.gif?v=3" alt="Apollo Mission Sim intro video preview (click for full video with sound)" width="100%"></a>

<p align="center"><a href="https://github.com/awdemos/apollo-mission-simulator/releases/download/intro-video/awdemos-apollo-mission-simulator-intro.mp4?v=3">Watch or download the intro video with sound (MP4)</a> | <a href="https://github.com/awdemos/apollo-mission-simulator/releases/download/intro-video/awdemos-apollo-mission-simulator-poster.jpg?v=3">Poster image</a></p>
<!-- /product-intro-video -->


An early-stage 3D Apollo mission simulator written in Rust with the Bevy game engine. It models a Command Module (CM) interior with clickable panels, runs the original Apollo Guidance Computer flight software through the yaAGC emulator, and propagates the spacecraft with Keplerian orbital mechanics.

> **WARNING: Very early, buggy experience awaits.**

![Apollo Mission Simulator, exterior view](assets/images/apollo-exterior.jpg)

## What it does

- **Command Module interior**: A conical frustum hull built to the dimensions in the NASA Operations Handbook (3.91 m base diameter, 3.48 m height).
- **Interactive panels**: Clickable switches, circuit breakers, DSKY (Display and Keyboard) keys, FDAI (Flight Director Attitude Indicator) display, and event timer, wired to spacecraft subsystems.
- **Real AGC integration**: The Apollo Guidance Computer is the actual yaAGC emulator running Comanche055, the Apollo 11 Command Module flight program. The 3D DSKY is a real terminal for that computer, so pressing V37E sends V37E to the AGC. The channel bridge, DSKY keycodes, and display decode are covered by unit tests.
- **Lunar orbit**: An elliptical, inclined orbit propagated with Keplerian mechanics. The sky ephemeris and launch window are set to the Apollo 11 epoch (1969-07-16 13:32 UTC).
- **Fault scenarios**: 30 implemented scenarios, from electrical bus failures and cryogenic tank wiring faults to AGC program alarms and crew interface edge cases. Each one is a diagnostic exercise: observe, isolate, decide, act, verify. The [fault catalog](docs/faults-reference.md) documents the full 80-scenario design (F01 to F80); 30 are wired into the sim today.
- **Houston radio**: Ground control dialogue through the Mission Operations Control Room (MOCR) consoles: CAPCOM, FLIGHT, EECOM, GUIDO, FIDO, and SURGEON. An optional large language model (LLM) backend can generate responses from live spacecraft state instead of using only scripted lines.
- **Communications model**: A Unified S-Band data model with the correct carrier (2.2875 GHz, phase modulation) and subcarrier assignments (1.024 MHz data, 1.25 MHz voice, 768 kHz emergency), plus 20-bit telemetry word and frame layouts taken from the CuriousMarc Apollo comms restoration series. The sim models link rate, mode, and signal strength; it is not a live radio.

## Missions

- **Apollo 11**: Full lunar landing mission, prelaunch through trans-lunar injection (TLI), landing, and reentry.
- **Apollo 13**: Includes the scripted oxygen tank explosion at mission elapsed time (MET) 55:00:00.
- **Free Flight**: Open sandbox with no scripted events.

Scripted mission events fire on the MET clock whether you fly the checklist or watch: Apollo 11's staging marks (T+168s, T+170s, T+480s, T+482s, T+680s) and the Apollo 13 explosion each trigger exactly once, in order.

## Controls

Movement, interior and exterior:

- **WASD**: Move inside the capsule
- **Q/E/Space/Shift**: Vertical movement
- **RMB hold**: Look around (interior mode)
- **LMB**: Click switches, breakers, DSKY keys
- **Arrow keys**: Orbit the exterior camera
- **+/−** (or numpad +/−): Zoom

Flight and sim control, ignored while typing in a text field:

- **Tab**: Switch camera mode (Interior / Exterior / Free)
- **Escape**: Pause / resume
- **1–5**: Time warp presets (1×, 2×, 5×, 10×, 100×)
- **[ / ]**: Step time scale down / up
- **M**: Toggle manual RCS (reaction control system) mode
- **F1–F5**: Manual staging commands (S-IC separation, S-II ignition, S-II separation, S-IVB ignition, S-IVB cutoff)

## Building

You need:

- A Rust toolchain that supports Cargo edition 2021 (the edition declared in `Cargo.toml`)
- A C compiler and `make`, to build the yaAGC library
- `git`, to fetch the `virtualagc` submodule

Clone with submodules:

```bash
git clone --recurse-submodules https://github.com/awdemos/apollo-mission-simulator
```

If you already cloned without them:

```bash
git submodule update --init
```

`build.rs` links `libyaAGC.a`, so build the yaAGC library from the `virtualagc` submodule first (the submodule's own build instructions cover this), then point `VIRTUALAGC_DIR` at a directory that contains the submodule's `yaAGC/` headers and a `build/libyaAGC.a`:

```bash
VIRTUALAGC_DIR=/path/to/yaagc-dir cargo run --release
```

The binary is named `apollo-sim`.

### LLM-enhanced Houston radio (optional)

Build with the `llm-npcs` feature to enable LLM-generated ground control dialogue:

```bash
cargo run --release --features llm-npcs
```

Configure the backend with environment variables:

```bash
export HOUSTON_LLM_API_KEY="your-api-key"       # Required for Enhanced mode
export HOUSTON_LLM_URL="https://api.openai.com"  # Default
export HOUSTON_LLM_MODEL="gpt-4o"                # Default
```

In mission setup, select "Houston Radio: Enhanced" (auto-detected when an API key is present). Enhanced mode needs network access and a working key. Without the feature flag, only scripted Classic dialogue is available.

## Testing

```bash
cargo test                    # unit tests: AGC bridge, DSKY, faults, timeline, ...
cargo check --all-targets     # must be warning-free
```

There is also a headless boot smoke test:

```bash
scripts/headless-smoke.sh
```

It starts the built binary under `xvfb-run` and fails if the process crashes in the first seconds. Install `xvfb` (for example `apt install xvfb` on Debian and Ubuntu) before running it.

## Repository layout

- `src/`: Rust source, one module per subsystem (`src/agc`, `src/panels`, `src/mission`, `src/physics`, `src/systems`, and so on)
- `assets/`: AGC program binaries (`Comanche055.bin`, `Luminary099.bin`), fonts, textures, and images
- `virtualagc/`: yaAGC submodule
- `docs/faults-reference.md`: the fault scenario catalog
- `AGENTS.md`, `docs/verus/`, `docs/superpowers/`, `docs/architecture-review.html`: internal development notes, not user documentation

## License

Licensed under the GNU General Public License v2.0 or later. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md) for details.

The GPL is required because this project statically links with yaAGC, which is GPL-licensed. The original Apollo Guidance Computer software (Comanche055, Luminary099, and others) is in the public domain as a work of the US Government.

## Attribution

- **yaAGC**: Ronald S. Burkey and the Virtual AGC Project (https://www.ibiblio.org/apollo/)
- **Bevy engine**: Bevy Contributors (https://bevyengine.org/)
- **Historical data**: NASA Operations Handbook, CuriousMarc Apollo comms series
