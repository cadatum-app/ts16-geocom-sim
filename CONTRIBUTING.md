# Contributing to ts16-geocom-sim

Thank you for helping improve `ts16-geocom-sim`! This project is licensed under **MPL-2.0** so surveying developers and robotics teams can share Leica Captivate / TS16 (RH16) GeoCOM simulator improvements openly while using `ts16-sim` freely in commercial CI pipelines.

## Before Opening a Pull Request

Run all three checks locally (the same checks enforced in CI):

```bash
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## Contribution Rules

- **No proprietary manuals or real site data.** Never commit copyrighted vendor PDFs/manuals, firmware dumps, instrument serial numbers, or real client survey coordinates/captures.
- **Keep `docs/FIDELITY.md` and `tests/ts16_census.rs` honest.** Clearly label whether an RPC's reply format or timing was observed on a real TS16 + RH16, kept from `ts20-geocom-sim`, or approximated.
- **Preserve the `workload.py` simulator safety check.** `tools/workload.py` refuses to send motion commands unless the instrument reports the default simulator identity (`"TS16"`, serial `1000000`). Never weaken this guardrail.
- **Add unit tests** in `src/instrument.rs` or `tests/` covering any new or updated GeoCOM RPCs.

## Great Areas for Contributions

- Expanding real TS16 + RH16 Captivate RPC return-code census coverage (`tests/ts16_census.rs`)
- Additional GeoCOM procedures, timing fidelity, and lock/ATR behaviour
- Cross-platform serial / Bluetooth SPP / virtual COM test helpers

## License

All contributions to files in this repository are licensed under the **Mozilla Public License 2.0** (`LICENSE`).
