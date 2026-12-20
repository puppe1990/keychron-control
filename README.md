# Keychron Control

Desktop app built with **Tauri 2** to control the Keychron K3 Pro ANSI RGB over
the VIA raw HID interface (`usagePage 0xFF60`).

- **Lighting:** brightness, effect (22 stock modes + the custom **Grêmio** mode 23
  and **Laranja** mode 24), speed and color — apply and save to EEPROM. Hex color
  field and **live preview** (RAM) while you edit; **Apply & save** persists. The
  color's brightness value drives the brightness slider (`#000000` = off). In the
  Grêmio effect the three bands are shades of the selected blue (light, base,
  deep); no white/black bands. The Laranja effect is a smooth diagonal orange
  gradient (deep, orange, light) with a fixed palette; brightness and speed still
  apply.
- **Shortcuts:** visual keymap editor for 4 layers (Mac base/Fn, Win base/Fn),
  keycode search and write with readback.
- **Battery:** percentage, bar and voltage (mV) through the firmware's custom VIA channel.
- **Status:** connection, VIA protocol version and layer count.
- **i18n:** English and Portuguese (pt-BR). Follows the system language on first
  run and remembers the choice (`localStorage`).

![Lighting](docs/lighting.png)

## Requirements

- macOS (tested). Tauri also runs on Windows/Linux; HID access uses `hidapi`.
- Node.js 18+ and Rust (stable).
- Keychron K3 Pro ANSI RGB.
- For battery, the Grêmio (23) and Laranja (24) modes and the per-LED debug
  channels: custom firmware
  ([keychron-k3-pro-fix](https://github.com/puppe1990/keychron-k3-pro-fix)).
  Keymap and the 22 stock RGB modes also work with the stock firmware.

## Run

```bash
# NODE_ENV=production may omit devDependencies; --include=dev avoids that
npm install --include=dev
npm run dev
```

## Build

```bash
npm run build
```

The `.app` and `.dmg` are written to:

```
src-tauri/target/release/bundle/macos/Keychron Control.app
src-tauri/target/release/bundle/dmg/
```

## How it works

- `hidapi` opens the vendor interface `0xFF60` (VID `0x3434`, PID `0x0230`) and
  speaks the VIA protocol.
- Keymap: `get=0x04`, `set=0x05`, bulk dump via `get_buffer=0x12`.
- RGB: custom channel `3`; value ids `1` brightness, `2` effect, `3` speed,
  `4` color (hue/sat); `save=0x09`.
- Battery: custom channel `0`; value `1` percentage, `2` voltage in mV (LE).
- Debug (custom firmware, channel `0`): `3` nine per-LED PWM entries per request,
  `4` CKLED2001 driver IDs, `5` actual driver PWM vs MCU buffer for one LED.
- The RGB state is polled every 1.5 s so changes made with the keyboard's own
  keys show up in the app. Polling pauses while a control is focused and while
  the form is dirty, so a color/effect you are editing is not overwritten.
- Lighting edits are previewed live (debounced `rgb_set`, RAM only). The hex
  field accepts `#RRGGBB` or `RRGGBB`; the color input syncs both ways.
- A dedicated HID worker thread keeps `HidApi`/device open; async Tauri commands
  (`spawn_blocking`) send jobs to it. This avoids re-enumerating HID on every
  call (which crashed inside hidapi on macOS).
- The keymap dump only happens when the **Shortcuts** tab is opened.
- i18n lives in `ui/i18n.js` with `en` and `pt-BR` dictionaries; the selected
  locale is stored in `localStorage`.

## Grêmio effect (mode 23)

Custom firmware only. Three diagonal bands in shades of the selected blue
(light, base, deep) scroll across the matrix. The color picker sets the base
blue (hue/sat plus the brightness slider); the effect derives the lighter
(sat 2/3) and deeper (value 3/5) blues. Select effect `23`, pick the base blue,
then **Apply** (RAM) or **Apply & save** (EEPROM). A DFU firmware flash resets
the VIA EEPROM, so reapply and save after flashing.

## Laranja effect (mode 24)

Custom firmware only. A continuous diagonal orange gradient — deep orange
(`#B03A00`), orange (`#FF7300`) and light orange (`#FFBE55`) — scrolls across the
matrix (triangle wave over a 360-step diagonal cycle). The palette is fixed; the
brightness slider scales it and speed controls the scroll. Select effect `24`,
then **Apply** (RAM) or **Apply & save** (EEPROM).

## CLI

`viactl` is a small debug CLI built with the app:

```bash
cd src-tauri
cargo build --release --bin viactl
./target/release/viactl status          # protocol + layers
./target/release/viactl rgb             # brightness/effect/speed/hue/sat
./target/release/viactl effect 23       # switch mode (not saved)
./target/release/viactl color 170 255   # hue/sat (170/255 = pure blue)
./target/release/viactl save            # persist current RGB state
./target/release/viactl leds            # 84 per-LED PWM values from the driver buffer
./target/release/viactl drivers         # CKLED2001 IDs (0x77 and 0x74)
./target/release/viactl pwm 74          # actual driver PWM vs MCU buffer for one LED
./target/release/viactl battery
./target/release/viactl key 0 0 0
./target/release/viactl dump 0
```

## Tests

```bash
cd src-tauri
cargo test
```

12 protocol tests with a `MockTransport` (no hardware): version, layers, keycode
get/set, 7-chunk dump, RGB get/set, battery, nine-LED color chunks, driver IDs
and PWM readback.
The `rgb_set` test caught a real bug: 4 extra reads even when hue/sat were
already provided.

## License

MIT — see [LICENSE](LICENSE).
