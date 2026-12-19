# Keychron Control

App desktop em **Tauri 2** para controlar o Keychron K3 Pro ANSI RGB pela
interface VIA (raw HID, `usagePage 0xFF60`):

- **Iluminação:** brilho, efeito (22 modos), velocidade e cor — aplicar e salvar na EEPROM.
- **Atalhos:** editor visual do keymap, 4 layers (Mac base/Fn, Win base/Fn), busca de
  keycode e aplicação com readback.
- **Bateria:** percentual, barra e tensão (mV) via canal VIA custom do firmware.
- **Status:** conexão, versão do protocolo VIA e número de layers.

![Iluminação](docs/lighting.png)

## Requisitos

- macOS (testado). Tauri também roda em Windows/Linux; o acesso HID usa `hidapi`.
- Node.js 18+ e Rust (stable).
- Teclado Keychron K3 Pro ANSI RGB.
- Para a leitura de bateria via VIA: firmware custom com o canal de bateria
  ([keychron-k3-pro-fix](https://github.com/puppe1990/keychron-k3-pro-fix)).
  Edição de keymap e RGB funcionam com o firmware original também.

## Rodar

```bash
# NODE_ENV=production pode omitir devDependencies; --include=dev evita isso
npm install --include=dev
npm run dev
```

## Build

```bash
npm run build
```

O `.app` e o `.dmg` ficam em:

```
src-tauri/target/release/bundle/macos/Keychron Control.app
src-tauri/target/release/bundle/dmg/
```

## Como funciona

- `hidapi` abre a interface vendor `0xFF60` (VID `0x3434`, PID `0x0230`) e fala
  o protocolo VIA.
- Keymap: `get=0x04`, `set=0x05`, dump em bloco via `get_buffer=0x12`.
- RGB: canal custom `3`; value ids `1` brilho, `2` efeito, `3` velocidade,
  `4` cor (hue/sat); `save=0x09`.
- Bateria: canal custom `0`; value `1` percentual, `2` tensão em mV (LE).
- Worker HID dedicado (thread fixa) mantém `HidApi`/device abertos; comandos
  Tauri `async` (`spawn_blocking`) enviam jobs para ele. Evita re-enumerar HID
  a cada chamada (crash do hidapi no macOS).
- O dump do keymap só acontece ao abrir a aba **Atalhos**.

## Testes

```bash
cd src-tauri
cargo test
```

9 testes de protocolo com um `MockTransport` (sem hardware): versão, layers,
get/set de keycode, dump em 7 chunks, RGB get/set e bateria.
O teste do `rgb_set` pegou um bug real: 4 leituras extras mesmo com hue/sat
já informados.

## Licença

MIT — veja [LICENSE](LICENSE).
