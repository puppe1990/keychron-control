use crate::protocol::{self, Transport};
use hidapi::{HidApi, HidDevice};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};

pub use crate::protocol::{Battery, RgbPatch, RgbState};

const VID: u16 = 0x3434;
const PID: u16 = 0x0230;
const VENDOR_USAGE_PAGE: u16 = 0xFF60;

#[derive(Debug, Clone)]
enum Request {
    Version,
    Layers,
    RgbGet,
    RgbSet(RgbPatch),
    LedColors(u8),
    DriverIds,
    PwmRead(u8),
    KeyGet { layer: u8, row: u8, col: u8 },
    KeySet { layer: u8, row: u8, col: u8, keycode: u16 },
    Dump { layer: u8 },
    Battery,
}

#[derive(Debug)]
enum Value {
    Version(u16),
    Layers(u8),
    Rgb(RgbState),
    LedColors(Vec<[u8; 3]>),
    DriverIds(crate::protocol::DriverIds),
    PwmRead(crate::protocol::PwmRead),
    Key(u16),
    Dump(Vec<Vec<u16>>),
    Battery(Battery),
}

struct Job {
    request: Request,
    reply: Sender<Result<Value, String>>,
}

fn worker() -> &'static Mutex<Sender<Job>> {
    static TX: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("hid-worker".into())
            .spawn(move || {
                let mut api: Option<HidApi> = None;
                let mut dev: Option<HidDevice> = None;
                while let Ok(job) = rx.recv() {
                    let result = handle(job.request, &mut api, &mut dev);
                    let _ = job.reply.send(result);
                }
            })
            .expect("não foi possível criar a thread HID");
        Mutex::new(tx)
    })
}

fn request(req: Request) -> Result<Value, String> {
    let (tx, rx) = mpsc::channel();
    worker()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .send(Job { request: req, reply: tx })
        .map_err(|_| "worker HID indisponível".to_string())?;
    rx.recv()
        .map_err(|_| "worker HID não respondeu".to_string())?
}

fn reopen(api: &mut Option<HidApi>, dev: &mut Option<HidDevice>) -> Result<(), String> {
    *dev = None;

    let hid = HidApi::new().map_err(|e| format!("HID: {e}"))?;
    let path = hid
        .device_list()
        .find(|d| {
            d.vendor_id() == VID && d.product_id() == PID && d.usage_page() == VENDOR_USAGE_PAGE
        })
        .map(|d| d.path().to_owned())
        .ok_or_else(|| "Keychron K3 Pro (interface VIA 0xFF60) não encontrado".to_string())?;
    let device = hid.open_path(&path).map_err(|e| format!("open: {e}"))?;

    *api = Some(hid);
    *dev = Some(device);
    Ok(())
}

fn handle(
    req: Request,
    api: &mut Option<HidApi>,
    dev: &mut Option<HidDevice>,
) -> Result<Value, String> {
    let mut last_error = String::new();

    for _ in 0..2 {
        if dev.is_none() {
            if let Err(e) = reopen(api, dev) {
                last_error = e;
                continue;
            }
        }

        let device = dev.as_ref().expect("device aberto");
        match execute(&req, device) {
            Ok(value) => return Ok(value),
            Err(e) => {
                last_error = e;
                *dev = None;
                *api = None;
            }
        }
    }

    Err(last_error)
}

fn hid_send(dev: &HidDevice, cmd: &[u8]) -> Result<Vec<u8>, String> {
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

struct HidTransport<'a> {
    dev: &'a HidDevice,
}

impl Transport for HidTransport<'_> {
    fn send(&mut self, cmd: &[u8]) -> Result<Vec<u8>, String> {
        hid_send(self.dev, cmd)
    }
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

fn fallback_battery() -> Battery {
    if let Some(percent) = battery_from_macos() {
        return Battery {
            percent,
            millivolts: 0,
            available: true,
            source: "macOS".into(),
        };
    }
    Battery {
        percent: 0,
        millivolts: 0,
        available: false,
        source: "none".into(),
    }
}

fn execute(req: &Request, dev: &HidDevice) -> Result<Value, String> {
    let mut t = HidTransport { dev };

    match req {
        Request::Version => protocol::version(&mut t).map(Value::Version),
        Request::Layers => protocol::layers(&mut t).map(Value::Layers),
        Request::RgbGet => protocol::rgb_get(&mut t).map(Value::Rgb),
        Request::RgbSet(patch) => protocol::rgb_set(&mut t, patch).map(Value::Rgb),
        Request::LedColors(start) => protocol::led_colors(&mut t, *start).map(Value::LedColors),
        Request::DriverIds => protocol::driver_ids(&mut t).map(Value::DriverIds),
        Request::PwmRead(index) => protocol::pwm_read(&mut t, *index).map(Value::PwmRead),
        Request::KeyGet { layer, row, col } => {
            protocol::get_keycode(&mut t, *layer, *row, *col).map(Value::Key)
        }
        Request::KeySet {
            layer,
            row,
            col,
            keycode,
        } => protocol::set_keycode(&mut t, *layer, *row, *col, *keycode).map(Value::Key),
        Request::Dump { layer } => protocol::dump_keymap(&mut t, *layer).map(Value::Dump),
        Request::Battery => {
            let battery = protocol::battery(&mut t)?;
            Ok(Value::Battery(if battery.available {
                battery
            } else {
                fallback_battery()
            }))
        }
    }
}

pub fn protocol_version() -> Result<u16, String> {
    match request(Request::Version)? {
        Value::Version(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn layer_count() -> Result<u8, String> {
    match request(Request::Layers)? {
        Value::Layers(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn get_keycode(layer: u8, row: u8, col: u8) -> Result<u16, String> {
    match request(Request::KeyGet { layer, row, col })? {
        Value::Key(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn set_keycode(layer: u8, row: u8, col: u8, keycode: u16) -> Result<u16, String> {
    match request(Request::KeySet {
        layer,
        row,
        col,
        keycode,
    })? {
        Value::Key(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn dump_keymap(layer: u8) -> Result<Vec<Vec<u16>>, String> {
    match request(Request::Dump { layer })? {
        Value::Dump(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn rgb_get() -> Result<RgbState, String> {
    match request(Request::RgbGet)? {
        Value::Rgb(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn rgb_set(patch: &RgbPatch) -> Result<RgbState, String> {
    match request(Request::RgbSet(patch.clone()))? {
        Value::Rgb(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn led_colors(start: u8) -> Result<Vec<[u8; 3]>, String> {
    match request(Request::LedColors(start))? {
        Value::LedColors(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn driver_ids() -> Result<crate::protocol::DriverIds, String> {
    match request(Request::DriverIds)? {
        Value::DriverIds(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn pwm_read(index: u8) -> Result<crate::protocol::PwmRead, String> {
    match request(Request::PwmRead(index))? {
        Value::PwmRead(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}

pub fn battery() -> Result<Battery, String> {
    match request(Request::Battery)? {
        Value::Battery(v) => Ok(v),
        _ => Err("resposta inesperada".into()),
    }
}
