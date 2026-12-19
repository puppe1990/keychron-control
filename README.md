# Keychron Control

Desktop app built with **Tauri 2** to control the Keychron K3 Pro ANSI RGB over
the VIA raw HID interface (`usagePage 0xFF60`).

- **Lighting:** brightness, effect (22 modes), speed and color — apply and save to EEPROM.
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
- For battery over VIA: custom firmware with the battery channel
  ([keychron-k3-pro-fix](https://github.com/puppe1990/keychron-k3-pro-fix)).
  Keymap and RGB editing also work with the stock firmware.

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
- A dedicated HID worker thread keeps `HidApi`/device open; async Tauri commands
  (`spawn_blocking`) send jobs to it. This avoids re-enumerating HID on every
  call (which crashed inside hidapi on macOS).
- The keymap dump only happens when the **Shortcuts** tab is opened.
- i18n lives in `ui/i18n.js` with `en` and `pt-BR` dictionaries; the selected
  locale is stored in `localStorage`.

## Tests

```bash
cd src-tauri
cargo test
```

9 protocol tests with a `MockTransport` (no hardware): version, layers, keycode
get/set, 7-chunk dump, RGB get/set and battery.
The `rgb_set` test caught a real bug: 4 extra reads even when hue/sat were
already provided.

## License

MIT — see [LICENSE](LICENSE).
