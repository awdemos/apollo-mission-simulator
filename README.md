# Apollo Mission Simulator

> **WARNING: Very early, buggy experience awaits.**

A 3D Apollo mission simulator built with Rust and the Bevy game engine. Features
a historically accurate Command Module interior, interactive control panels, a
real yaAGC-powered Apollo Guidance Computer, and realistic orbital mechanics.

![Apollo Mission Simulator — Exterior View](assets/images/apollo-exterior.jpg)

## Features

- **Historically Accurate CM Interior**: Conical frustum hull with accurate
  dimensions from NASA Operations Handbook (3.91m base, 3.48m height)
- **Interactive Panels**: Clickable switches, circuit breakers, DSKY keys, FDAI
  display, and event timer — all wired to spacecraft subsystems
- **Real AGC Integration**: Powered by the actual yaAGC emulator running
  Comanche055 (Apollo 11 CM software). The 3D DSKY is a real terminal for the
  AGC — press V37E and the AGC actually receives it. The channel bridge, DSKY
  keycodes, and display decode are covered by unit tests
- **Realistic Lunar Orbit**: Elliptical, inclined orbit with accurate Keplerian
  mechanics; the sky ephemeris and launch window are set to the Apollo 11
  epoch (1969-07-16 13:32 UTC)
- **30 Implemented Fault Scenarios**: From electrical bus failures and
  cryogenic tank wiring faults to AGC program alarms and crew interface edge
  cases. Each is a diagnostic puzzle: Observe → Isolate → Decide → Act →
  Verify. The [fault catalog](docs/faults-reference.md) documents the full
  80-scenario design (F01–F80); 30 are wired into the sim today
- **Houston Radio**: Ground control dialogue via authentic MOCR positions
  (CAPCOM, FLIGHT, EECOM, GUIDO, FIDO, SURGEON). Optional LLM-enhanced mode
  for dynamic, context-aware responses based on live spacecraft state
- **Historically Accurate Communications**: Unified S-Band data model with
  the correct carrier (2.2875 GHz, PM) and subcarrier assignments — 1.024 MHz
  data, 1.25 MHz voice, 768 kHz emergency — plus 20-bit telemetry word and
  frame layouts taken from the CuriousMarc Apollo comms restoration series.
  The sim models link rate, mode, and signal strength, not a live radio

## Missions

- **Apollo 11** — Full lunar landing mission (prelaunch → TLI → landing → reentry)
- **Apollo 13** — Includes the scripted oxygen tank explosion scenario at MET 55:00:00
- **Free Flight** — Open sandbox with no scripted events

Scripted mission events fire on the MET clock whether you fly the checklist or
watch: Apollo 11's staging marks (T+168s, T+170s, T+480s, T+482s, T+680s) and
the Apollo 13 explosion each trigger exactly once, in order.

## Controls

Movement (interior and exterior):

- **WASD** — Move inside the capsule
- **Q/E/Space/Shift** — Vertical movement
- **RMB Hold** — Look around (interior mode)
- **LMB** — Click switches, breakers, DSKY keys
- **Arrow keys** — Orbit the exterior camera
- **+/−** (or numpad +/−) — Zoom

Flight and sim control (ignored while typing in a text field):

- **Tab** — Switch camera mode (Interior / Exterior / Free)
- **Escape** — Pause / resume
- **1–5** — Time-warp presets (1×, 2×, 5×, 10×, 100×)
- **[ / ]** — Step time scale down / up
- **M** — Toggle manual RCS mode
- **F1–F5** — Manual staging commands (S-IC sep, S-II ignition, S-II sep,
  S-IVB ignition, S-IVB cutoff)

## Building

Requires Rust 1.79+ and the yaAGC library built from the
[virtualagc](https://github.com/rburkey2005/virtualagc) submodule:

```bash
git clone --recurse-submodules <repo-url>   # or: git submodule update --init
```

`build.rs` links `libyaAGC.a`; point `VIRTUALAGC_DIR` at a directory containing
the submodule's `yaAGC/` headers and a `build/libyaAGC.a` (the CI workflow
shows the minimal five-file build), then run:

```bash
VIRTUALAGC_DIR=/path/to/yaagc-dir cargo run --release
```

### LLM-Enhanced Houston Radio (Optional)

Build with the `llm-npcs` feature to enable AI-powered ground control dialogue:

```bash
cargo run --release --features llm-npcs
```

Set environment variables to configure the LLM backend:

```bash
export HOUSTON_LLM_API_KEY="your-api-key"       # Required for Enhanced mode
export HOUSTON_LLM_URL="https://api.openai.com"  # Default
export HOUSTON_LLM_MODEL="gpt-4o"                # Default
```

In mission setup, select "Houston Radio: Enhanced" (auto-detected when API key is
present). Without the feature flag, only scripted Classic dialogue is available.

## Testing

```bash
cargo test                    # 47 unit tests (AGC bridge, DSKY, faults, timeline, ...)
cargo check --all-targets     # must be warning-free
```

GitHub Actions runs both on every push and pull request, plus a headless boot
smoke test: `scripts/headless-smoke.sh` starts the built binary under `xvfb-run`
and fails if it crashes within the first seconds (needs `xvfb` installed; see
the script header for details).

## License

This project is licensed under the GNU General Public License v2.0 or later.
See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md) for details.

The GPL is required because this project statically links with yaAGC, which is
GPL-licensed. The original Apollo Guidance Computer software (Comanche055,
Luminary099, etc.) is in the public domain as a work of the US Government.

## Attribution

- **yaAGC**: Ronald S. Burkey and the Virtual AGC Project
  (https://www.ibiblio.org/apollo/)
- **Bevy Engine**: Bevy Contributors (https://bevyengine.org/)
- **Historical Data**: NASA Operations Handbook, CuriousMarc Apollo Comms series
