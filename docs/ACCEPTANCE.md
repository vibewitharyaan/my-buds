# Hardware acceptance

Device: realme Buds Air8 (`<device-address>`).
Host: macOS (Apple Silicon).

## M0 — transport (passed 2026-11-30)

- [x] Pairing and audio link already present in System Settings.
- [x] `IOBluetoothDevice.pairedDevices()` lists the Air8 with `vendor=true`.
- [x] SDP: `079A` → channel 15 (`Realme Haydn`), `1107` absent,
      `1101` → channel 12 (`TOTA`), Fast Pair `df21fe2c` → channel 17.
- [x] Control channel opens while macOS holds the A2DP audio link.
- [x] Battery query `AA 07 00 00 06 01 01 00 00` returns `0x8106`.
      Air8 reply: `AA 0F 00 00 06 81 01 08 00 00 03 01 50 02 50 03 00`
      (left 80, right 80, case present/level 0).
- [x] The full upstream driver connects, initialises, reads capabilities,
      battery, ANC, wear, EQ, gestures and firmware over the new transport.
- [x] No phone involved. realme Link was closed.

### Findings that changed the design

1. **Main run loop required.** Opening on a dedicated thread returns success but
   `isOpen()` never becomes true and no callbacks arrive. Opening on the main
   thread works. The channel now lives on the main thread; the session thread
   uses `dispatch_sync` for open/write/close and an mpsc channel for received
   bytes.
2. **First open always fails.** In a fresh process the first
   `openRFCOMMChannelAsync` returns `kIOReturnError` (`0xE00002BC`) and the
   channel object is created, but it never opens. The second attempt opens
   immediately. The transport retries, with a short timeout on attempts 1–2 and
   the full 12 s timeout on attempt 3.
3. **Open callback is unreliable.** Even a "successful" open may never deliver
   `rfcommChannelOpenComplete:status:`. `isOpen()` is the source of truth; the
   callback is only used to fail fast on a non-zero status.
4. **Plain SPP is firmware, not control.** On Air8, `1101` is `TOTA` on channel
   12. Do not fall back to it for control.
5. **The vendor channel can look like Fast Pair.** Channel 15 sometimes pushes
   Fast Pair Message Stream frames (`03 01 …`) before the OPPO frames. The
   driver ignores them by framing, so no special case is needed.

## Feature checklist

- [x] App connects at launch and on the 5 s rescan.
- [x] Battery, wear, ANC, EQ, gestures, firmware read at startup.
- [ ] Battery L/R/case correctness against the phone app.
- [ ] Wear state changes live when a bud is removed.
- [ ] ANC Off / Transparency / Smart / Deep / Medium / Light round-trip.
- [ ] ANC write with both buds out of ears returns the "put a bud in" message.
- [ ] EQ presets apply; custom EQ survives reconnect.
- [ ] BassWave level applies.
- [ ] Wind reduction and voice boost toggle and read back.
- [ ] Spatial audio toggles.
- [ ] Game mode toggles.
- [ ] Gesture change persists and the buds perform it.
- [ ] Find rings both buds; stop works.
- [ ] Fit test returns a result.
- [ ] Golden Sound reaches a stored profile.
- [ ] Dual/triple device list shows; switch works or is recorded as unsupported.
- [x] No Hi-Res, find-phone, auto-answer or update controls visible.
- [ ] Menu-bar panel opens on click; no Dock icon.
- [ ] Idle CPU near 0%; no network requests.
