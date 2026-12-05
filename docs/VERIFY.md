# Verify the simulator against a real TS16

These steps compare the simulator with a real TS16 using **read-only** GeoCOM queries. None of them
turns the instrument, switches the laser or changes a setting.

**Safety:** the TS16 is a robotic instrument. Only send the commands listed here. A person must
operate the instrument and stay with it. Do not run anything that turns it unattended.

## Set-up

1. Pair the PC with the TS16's **RH16** radio handle and note the **outgoing** Bluetooth COM port.
2. Close any other software connected to the TS16 (only one GeoCOM client at a time).
3. A TS16 has no Wi-Fi GeoCOM, and `compare.py` speaks TCP. Put a serial-to-TCP bridge in front
   of the COM port (for example `hub4com` on Windows or `socat` on Linux), listening on a
   local port such as 4001.
4. Start the simulator on the PC: `ts16-sim --tcp 127.0.0.1:1212`.

## Automatic comparison (recommended)

```bash
python tools/compare.py --sim 127.0.0.1:1212 --real 127.0.0.1:4001
```

`compare.py` sends **only** the read-only list below, one request at a time, to each side. It
prints both replies with their timing and flags differences in return code, number of fields or
field types. It also writes `compare-<date>.json`. Please send that file back.

## By hand (any TCP terminal app)

Send each line followed by CR LF, wait for the reply, and note it.

**Step 1: TrId**

```
%R1Q,0,7:
%R1Q,5004,8:
```

**Step 2: errors**

```
%R1Q,4242:
%R1Q,abc:
hello
```

**Step 3: identity and settings (read only)**

```
%R1Q,108:
%R1Q,110:
%R1Q,5100:
%R1Q,5008:
%R1Q,5117:
%R1Q,5009:
%R1Q,5011:
%R1Q,2009:
%R1Q,2011:
%R1Q,2026:
%R1Q,2031:
%R1Q,2151:
%R1Q,2154:
%R1Q,9008:
%R1Q,9012:
%R1Q,9030:
%R1Q,9042:
%R1Q,18006:
%R1Q,18008:
%R1Q,17009:
%R1Q,17023:0
%R1Q,17023:3
%R1Q,14001:
```

**Step 4: measurement replies without measuring**

```
%R1Q,2108:0,1
%R1Q,2116:0,1
%R1Q,2082:0,1
```
