# Changelog

## v0.1.0

Initial MPL-2.0 open-source release of `ts16-geocom-sim` (`ts16-sim`), an independent GeoCOM protocol simulator for Leica TS16 (Leica Captivate) robotic total stations over the RH16 radio handle.

- **TS16 + RH16 Fidelity:** Matches TS16 identity, timing, ATR window behaviour, unsupported camera/TPS1000 return codes, and an 86-query return-code census test (`tests/ts16_census.rs`).
- **Multiple Transports:** Serves GeoCOM simultaneously over serial/Bluetooth SPP (`--serial`) and TCP (`--wifi` / `--tcp` on port `1212`).
- **Interactive Scene & Endurance Tools:** Simulated moving/obstructed prism, reflectorless walls/ground, interactive console, `--fast` CI mode, JSONL logging, and simulator-guarded soak/comparison tools (`tools/`).
- **Rust Library & Cross-Platform Binaries:** Embeddable `ts16_sim` crate plus Windows x64, Linux x64, and Linux arm64 release binaries.
- **Full Protocol Details:** See `README.md` and `docs/FIDELITY.md` for complete RPC coverage and timing notes.
