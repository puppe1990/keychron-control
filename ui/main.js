const t = (key, vars) => (window.I18n ? window.I18n.t(key, vars) : key);

const EFFECTS = [
  [0, "None"],
  [1, "Solid Color"],
  [2, "Breathing"],
  [3, "Band Spiral Val"],
  [4, "Cycle All"],
  [5, "Cycle Left Right"],
  [6, "Cycle Up Down"],
  [7, "Rainbow Moving Chevron"],
  [8, "Cycle Out In"],
  [9, "Cycle Out In Dual"],
  [10, "Cycle Pinwheel"],
  [11, "Cycle Spiral"],
  [12, "Dual Beacon"],
  [13, "Rainbow Beacon"],
  [14, "Jellybean Raindrops"],
  [15, "Pixel Rain"],
  [16, "Typing Heatmap"],
  [17, "Digital Rain"],
  [18, "Reactive Simple"],
  [19, "Reactive Multiwide"],
  [20, "Reactive Multinexus"],
  [21, "Splash"],
  [22, "Solid Splash"],
  [23, "Grêmio"],
  [24, "Laranja"],
];

const CATALOG = [];
const add = (v, n, g) => CATALOG.push({ v, n, g });

add(0x0000, "— KC_NO", "Special");
add(0x0001, "▽ Transparent", "Special");
"ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("").forEach((ch, i) => add(0x04 + i, ch, "Letters"));
["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"].forEach((ch, i) =>
  add(0x1e + i, ch, "Numbers")
);
[
  ["Enter", 0x28],
  ["Esc", 0x29],
  ["Backspace", 0x2a],
  ["Tab", 0x2b],
  ["Space", 0x2c],
  ["-", 0x2d],
  ["=", 0x2e],
  ["[", 0x2f],
  ["]", 0x30],
  ["\\", 0x31],
  [";", 0x33],
  ["'", 0x34],
  ["`", 0x35],
  [",", 0x36],
  [".", 0x37],
  ["/", 0x38],
  ["Caps Lock", 0x39],
  ["PrtSc", 0x46],
  ["Scroll Lock", 0x47],
  ["Pause", 0x48],
  ["Insert", 0x49],
  ["Home", 0x4a],
  ["PgUp", 0x4b],
  ["Delete", 0x4c],
  ["End", 0x4d],
  ["PgDn", 0x4e],
  ["→", 0x4f],
  ["←", 0x50],
  ["↓", 0x51],
  ["↑", 0x52],
].forEach(([n, v]) => add(v, n, "Basic"));

[
  ["Left Ctrl", 0xe0],
  ["Left Shift", 0xe1],
  ["Left Alt/Option", 0xe2],
  ["Left Cmd/Win", 0xe3],
  ["Right Ctrl", 0xe4],
  ["Right Shift", 0xe5],
  ["Right Alt/Option", 0xe6],
  ["Right Cmd/Win", 0xe7],
].forEach(([n, v]) => add(v, n, "Modifiers"));

for (let i = 0; i < 12; i++) add(0x3a + i, `F${i + 1}`, "Function");

[
  ["Mute", 0xa8],
  ["Volume +", 0xa9],
  ["Volume −", 0xaa],
  ["Next track", 0xab],
  ["Previous track", 0xac],
  ["Play/Pause", 0xae],
  ["Brightness +", 0xbd],
  ["Brightness −", 0xbe],
].forEach(([n, v]) => add(v, n, "Media / System"));

[
  ["Mission Control", 0x5f84],
  ["Launchpad", 0x5f85],
  ["Task View", 0x5f86],
  ["File Explorer", 0x5f87],
  ["Screenshot", 0x5f88],
  ["BT Host 1", 0x5f8b],
  ["BT Host 2", 0x5f8c],
  ["BT Host 3", 0x5f8d],
].forEach(([n, v]) => add(v, n, "Keychron"));

[
  ["RGB Toggle", 0x5cc2],
  ["RGB Mode", 0x5cc3],
  ["RGB Mode Reverse", 0x5cc4],
  ["Hue +", 0x5cc5],
  ["Hue −", 0x5cc6],
  ["Saturation +", 0x5cc7],
  ["Saturation −", 0x5cc8],
  ["RGB Brightness +", 0x5cc9],
  ["RGB Brightness −", 0x5cca],
  ["RGB Speed +", 0x5ccb],
  ["RGB Speed −", 0x5ccc],
].forEach(([n, v]) => add(v, n, "RGB"));

[
  ["MO(0)", 0x5220],
  ["MO(1) Fn", 0x5221],
  ["MO(2)", 0x5222],
  ["MO(3) Fn", 0x5223],
].forEach(([n, v]) => add(v, n, "Layers"));

[
  ["LOpt", 0x7e00],
  ["ROpt", 0x7e01],
  ["LCmd", 0x7e02],
  ["RCmd", 0x7e03],
  ["Task", 0x7e04],
  ["File", 0x7e05],
  ["Screenshot (custom)", 0x7e06],
  ["Cortana", 0x7e07],
  ["Siri", 0x7e08],
  ["BT Host 1 (custom)", 0x7e09],
  ["BT Host 2 (custom)", 0x7e0a],
  ["BT Host 3 (custom)", 0x7e0b],
  ["Battery Level", 0x7e0c],
].forEach(([n, v]) => add(v, n, "Custom"));

const KEY_NAMES = new Map();
for (const k of CATALOG) KEY_NAMES.set(k.v, k.n);

const NAME_PT = new Map([
  [0x0001, "▽ Transparente"],
  [0x002c, "Espaço"],
  [0x00a8, "Mudo"],
  [0x00ab, "Próxima faixa"],
  [0x00ac, "Faixa anterior"],
  [0x00bd, "Brilho +"],
  [0x00be, "Brilho −"],
  [0x00e0, "Ctrl esq."],
  [0x00e1, "Shift esq."],
  [0x00e2, "Alt/Option esq."],
  [0x00e3, "Cmd/Win esq."],
  [0x00e4, "Ctrl dir."],
  [0x00e5, "Shift dir."],
  [0x00e6, "Alt/Option dir."],
  [0x00e7, "Cmd/Win dir."],
  [0x5cc9, "Brilho RGB +"],
  [0x5cca, "Brilho RGB −"],
  [0x7e0c, "Nível da bateria"],
]);

function displayName(value, fallback) {
  if (window.I18n?.locale === "pt-BR" && NAME_PT.has(value)) {
    return NAME_PT.get(value);
  }
  return fallback;
}

function keyName(v) {
  if (v === 0x0000) return "—";
  if (v === 0x0001) return "▽";
  const base = KEY_NAMES.get(v) ?? `0x${v.toString(16).padStart(4, "0")}`;
  return displayName(v, base);
}

function range(a, b) {
  const out = [];
  for (let i = a; i <= b; i++) out.push(i);
  return out;
}

const LAYOUT = [
  range(0, 15).map((c) => ({ r: 0, c, w: 1 })),
  [...range(0, 12).map((c) => ({ r: 1, c, w: 1 })), { r: 1, c: 13, w: 2 }, { r: 1, c: 15, w: 1 }],
  [
    { r: 2, c: 0, w: 1.5 },
    ...range(1, 12).map((c) => ({ r: 2, c, w: 1 })),
    { r: 2, c: 13, w: 1.5 },
    { r: 2, c: 15, w: 1 },
  ],
  [
    { r: 3, c: 0, w: 1.75 },
    ...range(1, 11).map((c) => ({ r: 3, c, w: 1 })),
    { r: 3, c: 13, w: 2.25 },
    { r: 3, c: 15, w: 1 },
  ],
  [
    { r: 4, c: 0, w: 2.25 },
    ...range(2, 11).map((c) => ({ r: 4, c, w: 1 })),
    { r: 4, c: 13, w: 1.75 },
    { r: 4, c: 14, w: 1 },
    { r: 4, c: 15, w: 1 },
  ],
  [
    { r: 5, c: 0, w: 1.25 },
    { r: 5, c: 1, w: 1.25 },
    { r: 5, c: 2, w: 1.25 },
    { r: 5, c: 6, w: 6.25 },
    { r: 5, c: 10, w: 1 },
    { r: 5, c: 11, w: 1 },
    { r: 5, c: 12, w: 1 },
    { r: 5, c: 13, w: 1 },
    { r: 5, c: 14, w: 1 },
    { r: 5, c: 15, w: 1 },
  ],
];

const state = {
  layer: 0,
  dump: null,
  selected: null,
  rgb: null,
  rgbDirty: false,
  lastKeyValue: null,
};

const $ = (id) => document.getElementById(id);

async function call(cmd, args) {
  if (!window.__TAURI__?.core?.invoke) {
    throw new Error(t("msg.noTauri"));
  }
  try {
    return await window.__TAURI__.core.invoke(cmd, args);
  } catch (e) {
    const msg = typeof e === "string" ? e : e?.message ?? JSON.stringify(e);
    throw new Error(msg);
  }
}

function setMsg(el, text, ok = false) {
  const node = typeof el === "string" ? $(el) : el;
  if (!node) return;
  node.textContent = text || "";
  node.className = "msg" + (text ? (ok ? " ok" : " err") : "");
}

function setStatus(connected, text) {
  const s = $("status");
  s.className = "status " + (connected ? "ok" : "err");
  $("status-text").textContent = text;
}

async function refreshStatus() {
  try {
    const s = await call("status");
    setStatus(
      true,
      t("status.connected", { protocol: s.protocol, layers: s.layers })
    );
  } catch (e) {
    setStatus(false, t("status.disconnected", { message: e.message }));
  }
}

/* ----------------------------- RGB ----------------------------- */

function hsvToRgb(h, s, v) {
  const c = v * s;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = v - c;
  let r = 0, g = 0, b = 0;
  if (h < 60) [r, g, b] = [c, x, 0];
  else if (h < 120) [r, g, b] = [x, c, 0];
  else if (h < 180) [r, g, b] = [0, c, x];
  else if (h < 240) [r, g, b] = [0, x, c];
  else if (h < 300) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return [r + m, g + m, b + m].map((n) => Math.round(n * 255));
}

function rgbToHsv(r, g, b) {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min;
  let h = 0;
  if (d !== 0) {
    if (max === r) h = 60 * (((g - b) / d) % 6);
    else if (max === g) h = 60 * ((b - r) / d + 2);
    else h = 60 * ((r - g) / d + 4);
  }
  if (h < 0) h += 360;
  return [h, max === 0 ? 0 : d / max, max];
}

function hueSatToHex(hue, sat) {
  const [r, g, b] = hsvToRgb((hue / 255) * 360, sat / 255, 1);
  return `#${[r, g, b].map((n) => n.toString(16).padStart(2, "0")).join("")}`;
}

function hexToHueSat(hex) {
  const m = hex.replace("#", "");
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(m.slice(i, i + 2), 16));
  const [h, s] = rgbToHsv(r, g, b);
  return [Math.round((h / 360) * 255), Math.round(s * 255)];
}

function hexToHsv(hex) {
  const m = hex.replace("#", "");
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(m.slice(i, i + 2), 16));
  return rgbToHsv(r, g, b);
}

function applyColorValueToBrightness() {
  const [, , v] = hexToHsv($("color").value);
  $("brightness").value = String(Math.round(v * 255));
  updateRangeLabels();
}

function updateRangeLabels() {
  $("brightness-val").textContent = $("brightness").value;
  $("speed-val").textContent = $("speed").value;
}

function applyRgbToControls(rgb) {
  state.rgb = rgb;
  $("brightness").value = rgb.brightness;
  $("speed").value = rgb.speed;
  $("effect").value = String(rgb.effect);
  const color = hueSatToHex(rgb.hue, rgb.sat);
  $("color").value = color;
  $("color-hex").value = color.toUpperCase();
  updateRangeLabels();
}

async function loadRgb() {
  try {
    const rgb = await call("rgb_get");
    applyRgbToControls(rgb);
    setMsg("rgb-msg", "");
  } catch (e) {
    setMsg("rgb-msg", t("msg.rgbReadFail", { message: e.message }));
  }
}

function rgbEquals(a, b) {
  return (
    a &&
    b &&
    a.brightness === b.brightness &&
    a.effect === b.effect &&
    a.speed === b.speed &&
    a.hue === b.hue &&
    a.sat === b.sat
  );
}

function rgbControlsFocused() {
  const el = document.activeElement;
  return el && ["brightness", "effect", "speed", "color", "color-hex"].includes(el.id);
}

async function pollRgb() {
  // VIA has no push events for lighting: poll the device state so changes made
  // with the keyboard's own keys (Fn+Q/Fn+W/...) show up in the app.
  if (state.rgbDirty || rgbControlsFocused()) return;
  try {
    const rgb = await call("rgb_get");
    if (!rgbEquals(state.rgb, rgb)) {
      applyRgbToControls(rgb);
    }
  } catch {
    // Disconnected keyboard: the status poll reports it.
  }
}

let liveTimer = 0;

function scheduleRgbPreview() {
  state.rgbDirty = true;
  clearTimeout(liveTimer);
  liveTimer = setTimeout(runRgbPreview, 120);
}

async function runRgbPreview() {
  clearTimeout(liveTimer);
  liveTimer = 0;
  const [hue, sat] = hexToHueSat($("color").value);
  const patch = {
    brightness: Number($("brightness").value),
    effect: Number($("effect").value),
    speed: Number($("speed").value),
    hue,
    sat,
  };
  try {
    state.rgb = await call("rgb_set", { patch });
    setMsg("rgb-msg", t("msg.rgbLive"), true);
  } catch (e) {
    setMsg("rgb-msg", t("msg.rgbFail", { message: e.message }));
  }
}

async function applyRgb(save) {
  const [hue, sat] = hexToHueSat($("color").value);
  const patch = {
    brightness: Number($("brightness").value),
    effect: Number($("effect").value),
    speed: Number($("speed").value),
    hue,
    sat,
    save,
  };
  try {
    const rgb = await call("rgb_set", { patch });
    state.rgbDirty = false;
    applyRgbToControls(rgb);
    setMsg("rgb-msg", save ? t("msg.rgbSaved") : t("msg.rgbApplied"), true);
  } catch (e) {
    setMsg("rgb-msg", t("msg.rgbFail", { message: e.message }));
  }
}

function buildEffects() {
  const select = $("effect");
  const current = select.value;
  select.innerHTML = "";
  for (const [v] of EFFECTS) {
    const o = document.createElement("option");
    o.value = String(v);
    o.textContent = `${v} · ${t(`effect.${v}`)}`;
    select.appendChild(o);
  }
  if (current) select.value = current;
}

/* ---------------------------- Keymap ---------------------------- */

function buildLayerTabs() {
  const box = $("layer-tabs");
  box.innerHTML = "";
  for (let i = 0; i < 4; i++) {
    const b = document.createElement("button");
    b.textContent = `${i} · ${t(`layer.${i}`)}`;
    b.className = i === state.layer ? "active" : "";
    b.onclick = async () => {
      state.layer = i;
      state.selected = null;
      state.lastKeyValue = null;
      $("apply-key").disabled = true;
      $("key-title").textContent = t("keymap.selectKey");
      $("key-current").textContent = "—";
      buildLayerTabs();
      await loadKeymap();
    };
    box.appendChild(b);
  }
}

function buildKeyboard() {
  const kb = $("keyboard");
  kb.innerHTML = "";
  for (const row of LAYOUT) {
    const rowEl = document.createElement("div");
    rowEl.className = "krow";
    for (const k of row) {
      const btn = document.createElement("button");
      btn.className = "key";
      btn.style.width = `${k.w * 44}px`;
      btn.dataset.r = k.r;
      btn.dataset.c = k.c;
      btn.onclick = () => selectKey(k.r, k.c, btn);
      rowEl.appendChild(btn);
    }
    kb.appendChild(rowEl);
  }
}

function renderKeyboard() {
  if (!state.dump) return;
  const buttons = $("keyboard").querySelectorAll(".key");
  for (const btn of buttons) {
    const r = Number(btn.dataset.r);
    const c = Number(btn.dataset.c);
    const v = state.dump?.[r]?.[c] ?? 0xffff;
    btn.textContent = v === 0xffff ? "?" : keyName(v);
    btn.classList.toggle("none", v === 0x0000 || v === 0x0001);
    if (state.selected && state.selected.r === r && state.selected.c === c) {
      btn.classList.add("selected");
    } else {
      btn.classList.remove("selected");
    }
  }
}

async function loadKeymap() {
  try {
    state.dump = await call("keymap_dump", { layer: state.layer });
    renderKeyboard();
    if (state.selected) {
      const v = state.dump[state.selected.r][state.selected.c];
      state.lastKeyValue = v;
      $("key-current").textContent = `${keyName(v)} · 0x${v
        .toString(16)
        .padStart(4, "0")}`;
    }
  } catch (e) {
    setMsg("key-msg", t("msg.keymapReadFail", { message: e.message }));
  }
}

function buildKeySelect(filter = "", selected = null) {
  const select = $("key-select");
  select.innerHTML = "";
  const f = filter.trim().toLowerCase();
  const groups = new Map();
  for (const k of CATALOG) {
    const name = displayName(k.v, k.n);
    const label = `${name}  (0x${k.v.toString(16).padStart(4, "0")})`;
    if (
      f &&
      !name.toLowerCase().includes(f) &&
      !label.toLowerCase().includes(f) &&
      !k.v.toString(16).includes(f)
    ) {
      continue;
    }
    if (!groups.has(k.g)) groups.set(k.g, []);
    groups.get(k.g).push({ ...k, label });
  }
  for (const [g, items] of groups) {
    const og = document.createElement("optgroup");
    og.label = t(`keyGroup.${g}`);
    for (const it of items) {
      const o = document.createElement("option");
      o.value = String(it.v);
      o.textContent = it.label;
      og.appendChild(o);
    }
    select.appendChild(og);
  }
  if (selected !== null) {
    const has = [...select.options].some((o) => Number(o.value) === selected);
    if (!has) {
      const o = document.createElement("option");
      o.value = String(selected);
      o.textContent = t("keymap.currentOption", {
        name: keyName(selected),
        hex: selected.toString(16).padStart(4, "0"),
      });
      select.prepend(o);
    }
    select.value = String(selected);
  }
}

function selectKey(r, c, btn) {
  state.selected = { r, c };
  const v = state.dump?.[r]?.[c] ?? 0xffff;
  state.lastKeyValue = v;
  $("key-title").textContent = t("keymap.keyTitle", { r, c });
  $("key-current").textContent = `${keyName(v)} · 0x${v
    .toString(16)
    .padStart(4, "0")}`;
  $("apply-key").disabled = false;
  $("key-search").value = "";
  buildKeySelect("", v);
  renderKeyboard();
}

async function applyKey() {
  if (!state.selected) return;
  const value = Number($("key-select").value);
  const { r, c } = state.selected;
  $("apply-key").disabled = true;
  try {
    const readback = await call("keymap_set", {
      layer: state.layer,
      row: r,
      col: c,
      keycode: value,
    });
    state.dump[r][c] = readback;
    state.lastKeyValue = readback;
    $("key-current").textContent = `${keyName(readback)} · 0x${readback
      .toString(16)
      .padStart(4, "0")}`;
    renderKeyboard();
    setMsg("key-msg", t("msg.keyApplied"), true);
  } catch (e) {
    setMsg("key-msg", t("msg.keyFail", { message: e.message }));
  } finally {
    $("apply-key").disabled = false;
  }
}

/* ---------------------------- Battery ---------------------------- */

async function loadBattery() {
  try {
    const b = await call("battery");
    if (!b.available) {
      $("batt-percent").textContent = "--%";
      $("batt-bar").style.width = "0%";
      $("batt-meta").textContent = "—";
      setMsg("batt-msg", t("msg.batteryUnavailable"));
      return;
    }
    $("batt-percent").textContent = `${b.percent}%`;
    const bar = $("batt-bar");
    bar.style.width = `${Math.max(0, Math.min(100, b.percent))}%`;
    bar.classList.toggle("low", b.percent <= 20);
    const volts = b.millivolts ? `${(b.millivolts / 1000).toFixed(2)} V · ` : "";
    $("batt-meta").textContent = t("battery.meta", { volts, source: b.source });
    setMsg("batt-msg", "");
  } catch (e) {
    setMsg("batt-msg", t("msg.batteryReadFail", { message: e.message }));
  }
}

/* ----------------------------- Init ----------------------------- */

function setupTabs() {
  document.querySelectorAll("#tabs button").forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll("#tabs button").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      document.querySelectorAll(".tab").forEach((tabEl) => tabEl.classList.remove("active"));
      $(`tab-${btn.dataset.tab}`).classList.add("active");
      if (btn.dataset.tab === "battery") loadBattery();
      if (btn.dataset.tab === "keymap" && !state.dump) loadKeymap();
    };
  });
}

function handleLocaleChange() {
  buildEffects();
  buildLayerTabs();
  if (state.dump) renderKeyboard();

  if (state.selected) {
    $("key-title").textContent = t("keymap.keyTitle", state.selected);
    const v = state.lastKeyValue ?? 0;
    $("key-current").textContent = `${keyName(v)} · 0x${v
      .toString(16)
      .padStart(4, "0")}`;
    buildKeySelect($("key-search").value, state.lastKeyValue);
  } else {
    $("key-title").textContent = t("keymap.selectKey");
    $("key-current").textContent = "—";
  }

  setMsg("rgb-msg", "");
  setMsg("key-msg", "");
  setMsg("batt-msg", "");
  refreshStatus();
  loadBattery();
}

async function init() {
  buildEffects();
  buildLayerTabs();
  buildKeyboard();
  setupTabs();

  $("brightness").oninput = () => {
    updateRangeLabels();
    scheduleRgbPreview();
  };
  $("speed").oninput = () => {
    updateRangeLabels();
    scheduleRgbPreview();
  };
  $("effect").onchange = scheduleRgbPreview;
  $("color").oninput = () => {
    $("color-hex").value = $("color").value.toUpperCase();
    applyColorValueToBrightness();
    scheduleRgbPreview();
  };
  $("color-hex").oninput = () => {
    const m = $("color-hex").value.trim().replace(/^#/, "");
    if (/^[0-9a-fA-F]{6}$/.test(m)) {
      $("color").value = `#${m.toLowerCase()}`;
      applyColorValueToBrightness();
      scheduleRgbPreview();
    } else {
      state.rgbDirty = true;
    }
  };
  $("color-hex").onblur = () => {
    const m = $("color-hex").value.trim().replace(/^#/, "");
    if (/^[0-9a-fA-F]{6}$/.test(m)) {
      $("color-hex").value = `#${m.toUpperCase()}`;
      $("color").value = `#${m.toLowerCase()}`;
      applyColorValueToBrightness();
      scheduleRgbPreview();
    } else {
      $("color-hex").value = $("color").value.toUpperCase();
    }
  };
  $("apply-rgb").onclick = () => applyRgb(false);
  $("save-rgb").onclick = () => applyRgb(true);
  $("apply-key").onclick = applyKey;
  $("refresh-batt").onclick = loadBattery;
  $("key-search").oninput = () =>
    buildKeySelect($("key-search").value, state.lastKeyValue);
  $("key-select").ondblclick = applyKey;

  window.addEventListener("i18n:changed", handleLocaleChange);

  await Promise.allSettled([refreshStatus(), loadRgb(), loadBattery()]);
  setInterval(refreshStatus, 10000);
  setInterval(loadBattery, 30000);
  setInterval(pollRgb, 1500);
}

window.addEventListener("DOMContentLoaded", init);
