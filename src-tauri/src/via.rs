use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, MutexGuard};

static HID_LOCK: Mutex<()> = Mutex::new(());

fn lock() -> MutexGuard<'static, ()> {
    HID_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

const VID: u16 = 0x3434;
const PID: u16 = 0x0230;
const VENDOR_USAGE_PAGE: u16 = 0xFF60;

fn open() -> Result<HidDevice, String> {
    let api = HidApi::new().map_err(|e| format!("HID: {e}"))?;
    let path = api
        .device_list()
        .find(|d| {
            d.vendor_id() == VID && d.product_id() == PID && d.usage_page() == VENDOR_USAGE_PAGE
        })
        .map(|d| d.path().to_owned())
        .ok_or_else(|| "Keychron K3 Pro (interface VIA 0xFF60) não encontrado".to_string())?;
    api.open_path(&path).map_err(|e| format!("open: {e}"))
}

fn send(dev: &HidDevice, cmd: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = [0u8; 33];
    out[0] = 0x00;
    let n = cmd.len().min(32);
    out[1..1 + n].copy_from_slice(&cmd[..n]);
    dev.write(&out).map_err(|e| format!("write: {e}"))?;
    let mut buf = [0u8; 64];
    let n = dev
        .read_timeout(&mut buf, 500)
        .map_err(|e| format!("read: {e}"))?;
    if n == 0 {
        return Err("sem resposta do teclado".into());
    }
    Ok(buf[..n].to_vec())
}

pub fn protocol_version() -> Result<u16, String> {
    let _guard = lock();
    let dev = open()?;
    let r = send(&dev, &[0x01])?;
    if r.len() < 3 {
        return Err("resposta curta".into());
    }
    Ok((r[1] as u16) << 8 | r[2] as u16)
}

pub fn layer_count() -> Result<u8, String> {
    let _guard = lock();
    let dev = open()?;
    let r = send(&dev, &[0x11])?;
    r.get(1).copied().ok_or_else(|| "resposta curta".into())
}

fn read_keycode(dev: &HidDevice, layer: u8, row: u8, col: u8) -> Result<u16, String> {
    let r = send(dev, &[0x04, layer, row, col])?;
    if r.len() < 6 {
        return Err("resposta curta".into());
    }
    Ok((r[4] as u16) << 8 | r[5] as u16)
}

pub fn get_keycode(layer: u8, row: u8, col: u8) -> Result<u16, String> {
    let _guard = lock();
    let dev = open()?;
    read_keycode(&dev, layer, row, col)
}

pub fn set_keycode(layer: u8, row: u8, col: u8, keycode: u16) -> Result<u16, String> {
    let _guard = lock();
    let dev = open()?;
    send(
        &dev,
        &[0x05, layer, row, col, (keycode >> 8) as u8, keycode as u8],
    )?;
    read_keycode(&dev, layer, row, col)
}

pub fn dump_keymap(layer: u8) -> Result<Vec<Vec<u16>>, String> {
    let _guard = lock();
    let dev = open()?;

    // 6 rows x 16 cols x 2 bytes = 192 bytes per layer.
    let total = 6 * 16 * 2;
    let base = (layer as u16) * total as u16;
    let mut bytes = Vec::with_capacity(total);

    let mut offset = 0u16;
    while offset < total as u16 {
        let size = (total as u16 - offset).min(28);
        let addr = base + offset;
        let r = send(
            &dev,
            &[0x12, (addr >> 8) as u8, addr as u8, size as u8],
        )?;
        let start = 4; // [cmd, high, low, size, data...]
        let end = start + size as usize;
        if r.len() < end {
            return Err("resposta curta no dump".into());
        }
        bytes.extend_from_slice(&r[start..end]);
        offset += size;
    }

    let mut rows = vec![vec![0u16; 16]; 6];
    for (row, row_values) in rows.iter_mut().enumerate() {
        for (col, value) in row_values.iter_mut().enumerate() {
            let i = (row * 16 + col) * 2;
            *value = (bytes[i] as u16) << 8 | bytes[i + 1] as u16;
        }
    }
    Ok(rows)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RgbState {
    pub brightness: u8,
    pub effect: u8,
    pub speed: u8,
    pub hue: u8,
    pub sat: u8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RgbPatch {
    pub brightness: Option<u8>,
    pub effect: Option<u8>,
    pub speed: Option<u8>,
    pub hue: Option<u8>,
    pub sat: Option<u8>,
    pub save: Option<bool>,
}

fn read_rgb(dev: &HidDevice) -> Result<RgbState, String> {
    let get = |value_id: u8| -> Result<u8, String> {
        let r = send(dev, &[0x08, 0x03, value_id])?;
        r.get(3).copied().ok_or_else(|| "resposta curta".into())
    };
    let brightness = get(1)?;
    let effect = get(2)?;
    let speed = get(3)?;
    let color = send(dev, &[0x08, 0x03, 0x04])?;
    Ok(RgbState {
        brightness,
        effect,
        speed,
        hue: color.get(3).copied().unwrap_or(0),
        sat: color.get(4).copied().unwrap_or(0),
    })
}

pub fn rgb_get() -> Result<RgbState, String> {
    let _guard = lock();
    let dev = open()?;
    read_rgb(&dev)
}

pub fn rgb_set(patch: &RgbPatch) -> Result<RgbState, String> {
    let _guard = lock();
    let dev = open()?;
    if let Some(v) = patch.brightness {
        send(&dev, &[0x07, 0x03, 0x01, v])?;
    }
    if let Some(v) = patch.effect {
        send(&dev, &[0x07, 0x03, 0x02, v])?;
    }
    if let Some(v) = patch.speed {
        send(&dev, &[0x07, 0x03, 0x03, v])?;
    }
    if patch.hue.is_some() || patch.sat.is_some() {
        let current = read_rgb(&dev).unwrap_or_default();
        let hue = patch.hue.unwrap_or(current.hue);
        let sat = patch.sat.unwrap_or(current.sat);
        send(&dev, &[0x07, 0x03, 0x04, hue, sat])?;
    }
    if patch.save.unwrap_or(false) {
        send(&dev, &[0x09, 0x03])?;
    }
    read_rgb(&dev)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Battery {
    pub percent: u8,
    pub millivolts: u16,
    pub available: bool,
    pub source: String,
}

fn battery_from_macos() -> Option<u8> {
    let out = std::process::Command::new("system_profiler")
        .arg("SPBluetoothDataType")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut in_keychron = false;
    for line in text.lines() {
        if line.contains("Keychron") {
            in_keychron = true;
        }
        if in_keychron && line.contains("Battery Level:") {
            let digits: String = line.chars().filter(|c| c.is_ascii_digit()).collect();
            if let Ok(v) = digits.parse::<u8>() {
                return Some(v.min(100));
            }
        }
    }
    None
}

pub fn battery() -> Result<Battery, String> {
    let via = (|| -> Result<Battery, String> {
        let _guard = lock();
        let dev = open()?;
        let p = send(&dev, &[0x08, 0x00, 0x01])?;
        if p.first() == Some(&0xff) {
            return Err("canal de bateria não suportado".into());
        }
        let percent = p.get(3).copied().unwrap_or(0);
        let v = send(&dev, &[0x08, 0x00, 0x02])?;
        let millivolts = v.get(3).copied().unwrap_or(0) as u16
            | ((v.get(4).copied().unwrap_or(0) as u16) << 8);
        Ok(Battery {
            percent,
            millivolts,
            available: true,
            source: "VIA".into(),
        })
    })();

    if let Ok(b) = via {
        return Ok(b);
    }

    if let Some(percent) = battery_from_macos() {
        return Ok(Battery {
            percent,
            millivolts: 0,
            available: true,
            source: "macOS".into(),
        });
    }

    Ok(Battery {
        percent: 0,
        millivolts: 0,
        available: false,
        source: "none".into(),
    })
}
