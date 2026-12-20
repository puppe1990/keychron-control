(() => {
  const messages = {
    en: {
      "tab.lighting": "Lighting",
      "tab.keymap": "Shortcuts",
      "tab.battery": "Battery",
      "status.connecting": "connecting…",
      "status.connected": "connected · VIA v{protocol} · {layers} layers",
      "status.disconnected": "disconnected — {message}",
      "light.title": "Lighting",
      "light.brightness": "Brightness",
      "light.effect": "Effect",
      "light.speed": "Speed",
      "light.color": "Color",
      "light.apply": "Apply",
      "light.applySave": "Apply & save",
      "hint.title": "How it works",
      "hint.text": "Brightness, effect, speed and color go straight through the keyboard's VIA interface (0xFF60). “Save” writes to EEPROM.",
      "hint.firmware": "Firmware: custom QMK with DEBOUNCE 30, no factory reset.",
      "keymap.title": "Shortcuts",
      "keymap.hint": "Click a key to view and change the keycode for the selected layer.",
      "keymap.selectKey": "Select a key",
      "keymap.search": "Search keycode",
      "keymap.searchPlaceholder": "e.g. Enter, F5, BT Host, RGB…",
      "keymap.apply": "Apply keycode",
      "keymap.keyTitle": "Key [{r}, {c}]",
      "keymap.currentOption": "Current · {name} (0x{hex})",
      "battery.title": "Battery",
      "battery.refresh": "Refresh",
      "battery.noReading": "No battery reading right now.",
      "battery.meta": "{volts}source: {source}",
      "battery.sourceTitle": "Source",
      "battery.sourceText": "The custom firmware exposes percentage and voltage through a VIA channel. If the keyboard is on Bluetooth and that channel doesn't answer, the app falls back to macOS.",
      "msg.noTauri": "Tauri API unavailable",
      "msg.rgbReadFail": "Failed to read RGB: {message}",
      "msg.rgbApplied": "Applied.",
      "msg.rgbSaved": "Applied and saved to EEPROM.",
      "msg.rgbLive": "Live preview — Apply & save to persist.",
      "msg.rgbFail": "Failed: {message}",
      "msg.keymapReadFail": "Failed to read the keymap: {message}",
      "msg.keyApplied": "Keycode applied.",
      "msg.keyFail": "Failed: {message}",
      "msg.batteryReadFail": "Failed to read battery: {message}",
      "msg.batteryUnavailable": "No battery reading right now.",
      "layer.0": "Mac base",
      "layer.1": "Mac Fn",
      "layer.2": "Win base",
      "layer.3": "Win Fn",
      "keyGroup.Special": "Special",
      "keyGroup.Letters": "Letters",
      "keyGroup.Numbers": "Numbers",
      "keyGroup.Basic": "Basic",
      "keyGroup.Modifiers": "Modifiers",
      "keyGroup.Function": "Function",
      "keyGroup.Media / System": "Media / System",
      "keyGroup.Keychron": "Keychron",
      "keyGroup.RGB": "RGB",
      "keyGroup.Layers": "Layers",
      "keyGroup.Custom": "Custom",
      "effect.0": "None",
      "effect.1": "Solid Color",
      "effect.2": "Breathing",
      "effect.3": "Band Spiral Val",
      "effect.4": "Cycle All",
      "effect.5": "Cycle Left Right",
      "effect.6": "Cycle Up Down",
      "effect.7": "Rainbow Moving Chevron",
      "effect.8": "Cycle Out In",
      "effect.9": "Cycle Out In Dual",
      "effect.10": "Cycle Pinwheel",
      "effect.11": "Cycle Spiral",
      "effect.12": "Dual Beacon",
      "effect.13": "Rainbow Beacon",
      "effect.14": "Jellybean Raindrops",
      "effect.15": "Pixel Rain",
      "effect.16": "Typing Heatmap",
      "effect.17": "Digital Rain",
      "effect.18": "Reactive Simple",
      "effect.19": "Reactive Multiwide",
      "effect.20": "Reactive Multinexus",
      "effect.21": "Splash",
      "effect.22": "Solid Splash",
      "effect.23": "Grêmio (3 blues)",
      "effect.24": "Orange gradient",
    },
    "pt-BR": {
      "tab.lighting": "Iluminação",
      "tab.keymap": "Atalhos",
      "tab.battery": "Bateria",
      "status.connecting": "conectando…",
      "status.connected": "conectado · VIA v{protocol} · {layers} camadas",
      "status.disconnected": "desconectado — {message}",
      "light.title": "Iluminação",
      "light.brightness": "Brilho",
      "light.effect": "Efeito",
      "light.speed": "Velocidade",
      "light.color": "Cor",
      "light.apply": "Aplicar",
      "light.applySave": "Aplicar e salvar",
      "hint.title": "Como funciona",
      "hint.text": "Brilho, efeito, velocidade e cor vão direto pela interface VIA (0xFF60) do teclado. “Salvar” grava na EEPROM.",
      "hint.firmware": "Firmware: QMK custom com DEBOUNCE 30, sem factory reset.",
      "keymap.title": "Atalhos",
      "keymap.hint": "Clique numa tecla para ver e trocar o keycode da layer selecionada.",
      "keymap.selectKey": "Selecione uma tecla",
      "keymap.search": "Buscar keycode",
      "keymap.searchPlaceholder": "ex.: Enter, F5, BT Host, RGB…",
      "keymap.apply": "Aplicar keycode",
      "keymap.keyTitle": "Tecla [{r}, {c}]",
      "keymap.currentOption": "Atual · {name} (0x{hex})",
      "battery.title": "Bateria",
      "battery.refresh": "Atualizar",
      "battery.noReading": "Sem leitura de bateria agora.",
      "battery.meta": "{volts}fonte: {source}",
      "battery.sourceTitle": "Fonte",
      "battery.sourceText": "O firmware custom expõe percentual e tensão por um canal VIA próprio. Se o teclado estiver em Bluetooth e o canal não responder, o app tenta ler a bateria pelo macOS.",
      "msg.noTauri": "API Tauri indisponível",
      "msg.rgbReadFail": "Falha ao ler RGB: {message}",
      "msg.rgbApplied": "Aplicado.",
      "msg.rgbSaved": "Aplicado e salvo na EEPROM.",
      "msg.rgbLive": "Prévia ao vivo — Apply & save para salvar.",
      "msg.rgbFail": "Falha: {message}",
      "msg.keymapReadFail": "Falha ao ler o keymap: {message}",
      "msg.keyApplied": "Keycode aplicado.",
      "msg.keyFail": "Falha: {message}",
      "msg.batteryReadFail": "Falha ao ler bateria: {message}",
      "msg.batteryUnavailable": "Sem leitura de bateria agora.",
      "layer.0": "Base Mac",
      "layer.1": "Fn Mac",
      "layer.2": "Base Win",
      "layer.3": "Fn Win",
      "keyGroup.Special": "Especial",
      "keyGroup.Letters": "Letras",
      "keyGroup.Numbers": "Números",
      "keyGroup.Basic": "Básico",
      "keyGroup.Modifiers": "Modificadores",
      "keyGroup.Function": "Função",
      "keyGroup.Media / System": "Mídia / Sistema",
      "keyGroup.Keychron": "Keychron",
      "keyGroup.RGB": "RGB",
      "keyGroup.Layers": "Camadas",
      "keyGroup.Custom": "Custom",
      "effect.0": "Nenhum",
      "effect.1": "Cor sólida",
      "effect.2": "Respiração",
      "effect.3": "Espiral de banda",
      "effect.4": "Ciclo completo",
      "effect.5": "Ciclo esquerda/direita",
      "effect.6": "Ciclo cima/baixo",
      "effect.7": "Arco-íris em chevron",
      "effect.8": "Ciclo fora/dentro",
      "effect.9": "Ciclo fora/dentro duplo",
      "effect.10": "Cata-vento",
      "effect.11": "Espiral",
      "effect.12": "Farol duplo",
      "effect.13": "Farol arco-íris",
      "effect.14": "Gotas de jellybean",
      "effect.15": "Chuva de pixels",
      "effect.16": "Mapa de calor de digitação",
      "effect.17": "Chuva digital",
      "effect.18": "Reativo simples",
      "effect.19": "Reativo multiwide",
      "effect.20": "Reativo multinexus",
      "effect.21": "Respingo",
      "effect.22": "Respingo sólido",
      "effect.23": "Grêmio (3 azuis)",
      "effect.24": "Gradiente laranja",
    },
  };

  const saved = localStorage.getItem("keychron.locale");
  let locale =
    saved && messages[saved]
      ? saved
      : (navigator.language || "en").toLowerCase().startsWith("pt")
        ? "pt-BR"
        : "en";

  function t(key, vars = {}) {
    const table = messages[locale] || messages.en;
    const value = table[key] ?? messages.en[key] ?? key;
    return String(value).replace(/\{(\w+)\}/g, (_, name) =>
      vars[name] !== undefined ? String(vars[name]) : `{${name}}`
    );
  }

  function apply(root = document) {
    root.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.getAttribute("data-i18n"));
    });
    root.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      el.setAttribute("placeholder", t(el.getAttribute("data-i18n-placeholder")));
    });
    root.querySelectorAll("[data-i18n-title]").forEach((el) => {
      el.setAttribute("title", t(el.getAttribute("data-i18n-title")));
    });
  }

  function setLocale(next) {
    if (!messages[next]) next = "en";
    locale = next;
    localStorage.setItem("keychron.locale", next);
    document.documentElement.lang = next;
    apply();
    const select = document.getElementById("locale");
    if (select) select.value = next;
    window.dispatchEvent(new CustomEvent("i18n:changed", { detail: next }));
  }

  window.I18n = {
    t,
    apply,
    setLocale,
    get locale() {
      return locale;
    },
  };

  document.addEventListener("DOMContentLoaded", () => {
    document.documentElement.lang = locale;
    const select = document.getElementById("locale");
    if (select) {
      select.value = locale;
      select.onchange = () => setLocale(select.value);
    }
    apply();
  });
})();
