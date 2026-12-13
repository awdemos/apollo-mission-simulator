# Verus formal-verification stubs (orphaned)

These two files are [Verus](https://verify.verus-lang.org/) verification
proofs written against the AGC's byte-parity routine and the telemetry
framing model. They were authored in `verus/` at the repo root but were
never wired into anything:

- not a Cargo target (no `[[bin]]`/`[lib]`/`[[test]]` includes them, and
  `build.rs` only builds the virtualagc C shim),
- not referenced by any Rust source (grep for `verus` finds only these
  files),
- require the Verus toolchain + `vstd` crate, not `cargo test`.

Contents:

- `smoke.rs` — byte-parity spec (`ones8`, `parity_spec`) and a proof that
  the implementation matches the spec (AGC parity check, yaAGC
  `PARITY`/checksum routines).
- `telemetry_model.rs` — `total_len` recursion bound for the PCM telemetry
  sample stream (26-byte header + 12 bytes per channel), with the lemma
  chain used to bound buffer growth.

They were moved here (2026-12-13, branch `deep-improve/ux`) during the
dead-code sweep because the repo root's `verus/` directory implied build
wiring that does not exist. Nothing is deleted: if the Verus toolchain is
ever adopted, these are the starting points — run them with `verus`
outside of Cargo, or promote them into a dedicated workspace.