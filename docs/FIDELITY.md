# Fidelity: how close each reply is to a real TS16

Four sources, in order of trust:

1. **Observed on a TS16**: recorded from a real Leica TS16 P 3" R1000 (Captivate 8.10.64) through
   its RH16 radio handle over Bluetooth SPP, on 2026-10-16. That covers a field controller's
   connect, prism, ATR, lock, search, joystick, face and station work, and a census of 86
   read-only queries. The simulator follows these replies.
2. **Kept from a TS20**: `ts16-sim` is derived from `ts20-sim`. Behaviour that was observed on a
   real TS20 (Captivate 11.0) but has not been seen on a TS16 is kept as it is. Both instruments
   run Leica's GeoCOM server, so this is likely but not certain.
3. **Manual**: the reply layout follows the Leica GeoCOM reference manual (TPS1200 / Nova).
4. **Assumed**: a reasonable guess, marked so it can be checked. [VERIFY.md](VERIFY.md) lists
   read-only commands that settle most of them.

`tests/ts16_census.rs` replays all 86 census queries and checks each return code against the
TS16's.

## Observed on a TS16

| Behaviour | Real TS16 | Simulator |
|---|---|---|
| TrId | Echoed (`%R1Q,5004,10:` → `%R1P,0,10:…`); 0 when the request has none | Same |
| `5004` CSV_GetInstrumentName | The model name, e.g. `"TS16 P 3\" R1000"` (escaped quote) | `"TS16"` by default (`--name`) |
| `5003` CSV_GetInstrumentNo | 7-digit serial | `1000000` by default (`--serial-number`) |
| `5034` CSV_GetSWVersion | `8,10,64` | Same (`--firmware`) |
| `5035` CSV_GetDeviceConfig | `900,4198046` | Same |
| `110` COM_GetSWVersion | `2,0,292` | Same |
| `113` COM_GetBinaryAvailable | `1` | Same |
| `5100` CSV_GetReflectorlessClass | `4` | Same |
| `5139` CSV_CheckProperty | `25` → 1, `44` → 0 (GeoCOM licence yes, authentication no) | Same (`--licence`) |
| `5039` CSV_CheckPower | `<capacity %>,2,2` | Same |
| `5011` CSV_GetIntTemp | `21.875` | Same (fixed) |
| `14001` SUP_GetConfig | `1,0,600000` | Same |
| Procedures the TS16 does not have | RC **3081** in a normal reply, `%R1P,0,<TrId>:3081`: `5009`, `5010`, `12003`, `8011`, `1040`, `1041`, `1044`, `17003`, `23669`, and every camera call (`23609`, `23611`, `23619`, `23624`, `23627`, `23636`, `23668`, `23671`) | Same; the matching setters and every 236xx call are assumed missing too |
| RC 27 with meaningless values | `17039` → `27,1318204856`; `23644` → `27,1318204856`; `23400` → `27` with three numbers and a string | Same numbers (`23400`'s string is empty) |
| `2108` before any measurement | RC 1285, angles, `0` | Same |
| `2082` with no distance | RC 1285 and eight zeros | Same |
| `2116` with no distance | RC **3** and `0,0,0` | Same |
| `17009` / `17031` in reflectorless | RC 3 with prism type **4** (`17031`: `4,""`) | Same |
| `2022` TMC_GetSignal | **1.1 s** (runs the EDM) | 1.1 s |
| `9129` (undocumented) | RC **27**, no values (the TS16 refuses it) | Same |
| `5245` (undocumented) | RC **27** with the byte `'b8'`, at once | Same |
| `5249` (undocumented) | RC **27** with `"","","",1318204940` | Same |
| `6043`, `9067` (undocumented) | `6043:1.0`, `9067:4` → RC 0 | RC 0; `6043` sets the prediction time (see Assumed) |
| `9068` (undocumented) | RC 0 with the kind `9067` set (`4`) | Same |
| `9013` AUT_LockIn | RC 0 after 0.13 to 0.34 s; RC **517** (`GRC_ATA_NO_TARGETS`) after 0.34 s with nothing in view | RC 0 after 0.1 to 0.3 s; RC 517 after 0.34 s |
| `9037` AUT_FineAdjust `0.000000,0.000000,0` | Found: 0.9 to 4.0 s. Nothing in the ATR field of view: RC 8710 after 1.8 to 2.5 s | 1.45 s + 27 s per rad off; nothing found: 1.8 to 2.5 s |
| `9028` AUT_ChangeFace `0,0,0` (no ATR) | RC 0 after 6.1 to 6.8 s | Same |
| `9027` AUT_MakePositioning `Hz,V,0,0,0` | RC 0 after 2.3 s (one turn seen) | 0.4 s + 0.5 s per radian of the larger axis |
| `9051` AUT_PS_SearchNext `±1,0` and `±1,1` (swing) | Found: 8.1 to 12.1 s. No prism: 6.2 to 13.0 s | Kept from a TS20 (see below) |
| `6001`/`6004`/`6002` joystick | `MOT_StartController(1)`, `MOT_SetVelocity(Hz,V rad/s)`, stop = `MOT_StopController(0)` + `MOT_StartController(2)`, 35 to 50 ms each | Same replies |
| `1059` EDM_SetEglIntensity | `3` and `0` → RC 0 | Same |
| Prism shot (mode 2), `2008:1,1` + `2108:19505,1` | 1.6 to 2.1 s | 1.6 to 1.9 s plus distance |
| Continuous EDM (mode 7, `2108:9506,1`) | First distance after lock-in about 1.7 s; then 20 to 390 ms per cycle; about 1.28 distances/s | 1.55 to 1.85 s first; 20 to 220 ms while it keeps running |
| Lock lost (obstruction) | `6021` reads 0 afterwards; **no relock** after the line of sight clears (50 s waited) | No relock |
| Response times (median, RH16) | Simple queries 24 to 40 ms; `TMC_GetAngle1` 88 ms; setters slower than a TS20's: `AUS_SetUserLockState` 75, `BAP_SetTargetType` 70 to 82, `AUT_SetLockFlyMode` 61, `AUS_SetUserAtrState` 58, `TMC_SetEdmMode` 57 ms | `--latency real` uses these medians with ±25 % jitter |

## Kept from a TS20 (not yet seen on a TS16)

- **Framing:** blank lines are ignored, and two requests in one write are answered in order.
- **`TMC_GetAngle1`:** its layout and constants.
- **`TMC_GetSimpleMea`:** RC 6 when its wait ends before the distance.
- **Lock:**
  - RC 1284 for a locked prism moving fast;
  - the lock following a walking prism;
  - the time from lock-in to "locked" (0.3 to 4.3 s).
- **Timing:**
  - reflectorless shots, 1.05 to 1.5 s;
  - PowerSearch, and where it leaves the telescope;
  - `AUT_PS_SearchWindow`;
  - fine adjust in a 20° × 10° window (26 s before RC 8710).
- **Prism names and constants:** `Leica Circ Prism` 0, `Leica Mini Prism` +17.5 mm. The TS16 gave the same.

## From the manual (layout), simulated behaviour

Everything else in the RPC table of the README:
- station and heights, orientation, coordinates, `TMC_GetFullMeas`, `TMC_QuickDist`;
- refraction and ppm settings;
- ATR and lock settings, search areas and the PowerSearch range;
- the motor controller and velocity;
- date and time, user prisms, the laser plummet, beeps, the display and the rest.

Field order and types follow the manual; values come from the simulated scene.

## Assumed (please verify)

| Item | Simulator | How to check |
|---|---|---|
| Prediction time after the prism is lost | The `6043` value plus 0.15 s; 1.15 s if `6043` was never sent. A TS20 sent `6043:1.0` predicted for about 1.15 s; on the TS16 the controller was blind (a 9.5 s wait), so it was not seen | A relock test with a longer `6043` |
| `9067` loss-of-lock search kind | Stored and read back by `9068`; no effect on behaviour (kind 4 gave no search on either instrument) | A relock test with other kinds |
| An RPC the simulator does not know at all | `%R1P,3081,<TrId>:3081` (the TS16 used `%R1P,0,…:3081` for documented procedures it lacks) | VERIFY.md step 2 |
| Setters of missing getters (`1007`, `1031`, `1032`, `1061`, `8012`) and every 236xx camera call | RC 3081 | Read-only check not possible for setters |
| `5165` CSV_GetVoltage | Follows the battery: 8400 mV when full (a TS16 said 8269 at 100 %) | VERIFY.md step 3 |
| Change face with ATR (`0,1,0`) | The TS16's 6.1 to 6.8 s turn plus a fine adjust | Human-operated |
| Turn speed for `9027` | As a TS20 | Human-operated timing |
| ATR field of view, ranges | Half field 0.012 rad; ATR 1000 m; PowerSearch 300 m; reflectorless 1000 m; prism EDM 3500 m | Data sheet values |
| Distance noise | Prism 0.8 mm + 1 ppm, reflectorless 1.5 mm + 2 ppm (1 sigma) | Data sheet class |
| `9013` AUT_LockIn with lock mode off | RC 8725 (`GRC_AUT_NO_LOCK`) | Human-operated |
| ATR commands in reflectorless mode | RC 8714 (`GRC_AUT_NOT_ENABLED`) | Human-operated |
| `9027` while in velocity mode | RC 1795 (`GRC_MOT_NOT_CONFIG`) | Human-operated |
| Date and time | UTC | VERIFY.md step 3 (`5008`) |
| Power-on settings | Prism target, EDM mode 2, round prism, ATR and lock off | Read after a TS16 restart |
