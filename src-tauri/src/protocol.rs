use serde::{Deserialize, Serialize};

pub trait Transport {
    fn send(&mut self, cmd: &[u8]) -> Result<Vec<u8>, String>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RgbState {
    pub brightness: u8,
    pub effect: u8,
    pub speed: u8,
    pub hue: u8,
    pub sat: u8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RgbPatch {
    pub brightness: Option<u8>,
    pub effect: Option<u8>,
    pub speed: Option<u8>,
    pub hue: Option<u8>,
    pub sat: Option<u8>,
    pub save: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DriverIds {
    pub status1: u8,
    pub id1: u8,
    pub status2: u8,
    pub id2: u8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PwmRead {
    pub status: [u8; 3],
    pub actual: [u8; 3],
    pub buffer: [u8; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Battery {
    pub percent: u8,
    pub millivolts: u16,
    pub available: bool,
    pub source: String,
}

fn keycode_from(response: &[u8]) -> Result<u16, String> {
    if response.len() < 6 {
        return Err("resposta curta".into());
    }
    Ok((response[4] as u16) << 8 | response[5] as u16)
}

pub fn version(t: &mut impl Transport) -> Result<u16, String> {
    let r = t.send(&[0x01])?;
    if r.len() < 3 {
        return Err("resposta curta".into());
    }
    Ok((r[1] as u16) << 8 | r[2] as u16)
}

pub fn layers(t: &mut impl Transport) -> Result<u8, String> {
    let r = t.send(&[0x11])?;
    r.get(1).copied().ok_or_else(|| "resposta curta".into())
}

pub fn get_keycode(
    t: &mut impl Transport,
    layer: u8,
    row: u8,
    col: u8,
) -> Result<u16, String> {
    let r = t.send(&[0x04, layer, row, col])?;
    keycode_from(&r)
}

pub fn set_keycode(
    t: &mut impl Transport,
    layer: u8,
    row: u8,
    col: u8,
    keycode: u16,
) -> Result<u16, String> {
    t.send(&[
        0x05,
        layer,
        row,
        col,
        (keycode >> 8) as u8,
        keycode as u8,
    ])?;
    get_keycode(t, layer, row, col)
}

pub fn dump_keymap(t: &mut impl Transport, layer: u8) -> Result<Vec<Vec<u16>>, String> {
    let total = 6 * 16 * 2;
    let base = (layer as u16) * total as u16;
    let mut bytes = Vec::with_capacity(total);

    let mut offset = 0u16;
    while offset < total as u16 {
        let size = (total as u16 - offset).min(28);
        let addr = base + offset;
        let r = t.send(&[0x12, (addr >> 8) as u8, addr as u8, size as u8])?;
        let start = 4;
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

fn get_rgb_value(t: &mut impl Transport, value_id: u8) -> Result<u8, String> {
    let r = t.send(&[0x08, 0x03, value_id])?;
    r.get(3).copied().ok_or_else(|| "resposta curta".into())
}

pub fn rgb_get(t: &mut impl Transport) -> Result<RgbState, String> {
    let brightness = get_rgb_value(t, 1)?;
    let effect = get_rgb_value(t, 2)?;
    let speed = get_rgb_value(t, 3)?;
    let color = t.send(&[0x08, 0x03, 0x04])?;
    Ok(RgbState {
        brightness,
        effect,
        speed,
        hue: color.get(3).copied().unwrap_or(0),
        sat: color.get(4).copied().unwrap_or(0),
    })
}

pub fn rgb_set(t: &mut impl Transport, patch: &RgbPatch) -> Result<RgbState, String> {
    if let Some(v) = patch.brightness {
        t.send(&[0x07, 0x03, 0x01, v])?;
    }
    if let Some(v) = patch.effect {
        t.send(&[0x07, 0x03, 0x02, v])?;
    }
    if let Some(v) = patch.speed {
        t.send(&[0x07, 0x03, 0x03, v])?;
    }
    if patch.hue.is_some() || patch.sat.is_some() {
        let (hue, sat) = match (patch.hue, patch.sat) {
            (Some(hue), Some(sat)) => (hue, sat),
            _ => {
                let current = rgb_get(t).unwrap_or_default();
                (
                    patch.hue.unwrap_or(current.hue),
                    patch.sat.unwrap_or(current.sat),
                )
            }
        };
        t.send(&[0x07, 0x03, 0x04, hue, sat])?;
    }
    if patch.save.unwrap_or(false) {
        t.send(&[0x09, 0x03])?;
    }
    rgb_get(t)
}

pub fn led_colors(t: &mut impl Transport, start: u8) -> Result<Vec<[u8; 3]>, String> {
    let r = t.send(&[0x08, 0x00, 0x03, start])?;
    if r.len() < 30 {
        return Err("resposta curta".into());
    }
    Ok((0..9)
        .map(|n| [r[3 + n * 3], r[4 + n * 3], r[5 + n * 3]])
        .collect())
}

pub fn driver_ids(t: &mut impl Transport) -> Result<DriverIds, String> {
    let r = t.send(&[0x08, 0x00, 0x04])?;
    if r.len() < 7 {
        return Err("resposta curta".into());
    }
    Ok(DriverIds {
        status1: r[3],
        id1: r[4],
        status2: r[5],
        id2: r[6],
    })
}

pub fn pwm_read(t: &mut impl Transport, index: u8) -> Result<PwmRead, String> {
    let r = t.send(&[0x08, 0x00, 0x05, index])?;
    if r.len() < 12 {
        return Err("resposta curta".into());
    }
    Ok(PwmRead {
        status: [r[3], r[4], r[5]],
        actual: [r[6], r[7], r[8]],
        buffer: [r[9], r[10], r[11]],
    })
}

pub fn battery(t: &mut impl Transport) -> Result<Battery, String> {
    let p = t.send(&[0x08, 0x00, 0x01])?;
    if p.first() == Some(&0xff) {
        return Ok(Battery {
            percent: 0,
            millivolts: 0,
            available: false,
            source: "unsupported".into(),
        });
    }
    let percent = p.get(3).copied().unwrap_or(0);
    let v = t.send(&[0x08, 0x00, 0x02])?;
    let millivolts = v.get(3).copied().unwrap_or(0) as u16
        | ((v.get(4).copied().unwrap_or(0) as u16) << 8);
    Ok(Battery {
        percent,
        millivolts,
        available: true,
        source: "VIA".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct MockTransport {
        responses: VecDeque<Vec<u8>>,
        sent: Vec<Vec<u8>>,
    }

    impl MockTransport {
        fn new(responses: Vec<Vec<u8>>) -> Self {
            Self {
                responses: responses.into(),
                sent: Vec::new(),
            }
        }
    }

    impl Transport for MockTransport {
        fn send(&mut self, cmd: &[u8]) -> Result<Vec<u8>, String> {
            self.sent.push(cmd.to_vec());
            self.responses
                .pop_front()
                .ok_or_else(|| "sem resposta mock".to_string())
        }
    }

    #[test]
    fn version_parses_response() {
        let mut t = MockTransport::new(vec![vec![0x01, 0x00, 0x0c]]);
        assert_eq!(version(&mut t).unwrap(), 12);
        assert_eq!(t.sent, vec![vec![0x01]]);
    }

    #[test]
    fn layers_parses_response() {
        let mut t = MockTransport::new(vec![vec![0x11, 0x04]]);
        assert_eq!(layers(&mut t).unwrap(), 4);
        assert_eq!(t.sent, vec![vec![0x11]]);
    }

    #[test]
    fn get_keycode_parses_esc() {
        let mut t = MockTransport::new(vec![vec![0x04, 0x00, 0x00, 0x00, 0x00, 0x29]]);
        assert_eq!(get_keycode(&mut t, 0, 0, 0).unwrap(), 0x0029);
        assert_eq!(t.sent, vec![vec![0x04, 0x00, 0x00, 0x00]]);
    }

    #[test]
    fn set_keycode_sends_set_then_reads() {
        let mut t = MockTransport::new(vec![
            vec![0x05, 0x00, 0x01, 0x01, 0x00, 0x1e],
            vec![0x04, 0x00, 0x01, 0x01, 0x00, 0x1e],
        ]);
        assert_eq!(set_keycode(&mut t, 0, 1, 1, 0x001e).unwrap(), 0x001e);
        assert_eq!(
            t.sent,
            vec![
                vec![0x05, 0x00, 0x01, 0x01, 0x00, 0x1e],
                vec![0x04, 0x00, 0x01, 0x01],
            ]
        );
    }

    fn dump_chunks() -> Vec<Vec<u8>> {
        let total = 6 * 16 * 2;
        let mut bytes = Vec::new();
        for i in 0..(6 * 16u16) {
            let kc = 0x0400 + i;
            bytes.push((kc >> 8) as u8);
            bytes.push(kc as u8);
        }

        let mut responses = Vec::new();
        let mut offset = 0usize;
        while offset < total {
            let size = (total - offset).min(28);
            let mut r = vec![0u8; 32];
            r[0] = 0x12;
            r[1] = (offset >> 8) as u8;
            r[2] = offset as u8;
            r[3] = size as u8;
            r[4..4 + size].copy_from_slice(&bytes[offset..offset + size]);
            responses.push(r);
            offset += size;
        }
        responses
    }

    #[test]
    fn dump_keymap_requests_7_chunks_and_assembles() {
        let mut t = MockTransport::new(dump_chunks());
        let dump = dump_keymap(&mut t, 0).unwrap();

        assert_eq!(dump.len(), 6);
        assert_eq!(dump[0].len(), 16);
        assert_eq!(dump[0][0], 0x0400);
        assert_eq!(dump[0][1], 0x0401);
        assert_eq!(dump[5][15], 0x045f);

        assert_eq!(t.sent.len(), 7);
        let offsets: Vec<u16> = t
            .sent
            .iter()
            .map(|cmd| (cmd[1] as u16) << 8 | cmd[2] as u16)
            .collect();
        assert_eq!(offsets, vec![0, 28, 56, 84, 112, 140, 168]);
        let sizes: Vec<u8> = t.sent.iter().map(|cmd| cmd[3]).collect();
        assert_eq!(sizes, vec![28, 28, 28, 28, 28, 28, 24]);
    }

    #[test]
    fn led_colors_reads_nine_leds() {
        let mut response = vec![0u8; 32];
        response[0] = 0x08;
        response[1] = 0x00;
        response[2] = 0x03;
        for n in 0..9 {
            response[3 + n * 3] = 10 + n as u8;
            response[4 + n * 3] = 20;
            response[5 + n * 3] = 30;
        }

        let mut t = MockTransport::new(vec![response]);
        let leds = led_colors(&mut t, 9).unwrap();

        assert_eq!(leds.len(), 9);
        assert_eq!(leds[0], [10, 20, 30]);
        assert_eq!(leds[8], [18, 20, 30]);
        assert_eq!(t.sent, vec![vec![0x08, 0x00, 0x03, 9]]);
    }

    #[test]
    fn driver_ids_reads_both_drivers() {
        let mut t = MockTransport::new(vec![vec![
            0x08, 0x00, 0x04, 0x00, 0x8a, 0x00, 0x8a,
        ]]);
        let ids = driver_ids(&mut t).unwrap();

        assert_eq!(ids.status1, 0);
        assert_eq!(ids.id1, 0x8a);
        assert_eq!(ids.status2, 0);
        assert_eq!(ids.id2, 0x8a);
        assert_eq!(t.sent, vec![vec![0x08, 0x00, 0x04]]);
    }

    #[test]
    fn pwm_read_compares_driver_and_buffer() {
        let mut t = MockTransport::new(vec![vec![
            0x08, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x64, 0xc8, 0x00, 0x63, 0xc7,
        ]]);
        let p = pwm_read(&mut t, 74).unwrap();

        assert_eq!(p.status, [0, 0, 0]);
        assert_eq!(p.actual, [0x00, 0x64, 0xc8]);
        assert_eq!(p.buffer, [0x00, 0x63, 0xc7]);
        assert_eq!(t.sent, vec![vec![0x08, 0x00, 0x05, 74]]);
    }

    #[test]
    fn rgb_get_parses_values() {
        let mut t = MockTransport::new(vec![
            vec![0x08, 0x03, 0x01, 200],
            vec![0x08, 0x03, 0x02, 5],
            vec![0x08, 0x03, 0x03, 127],
            vec![0x08, 0x03, 0x04, 10, 20],
        ]);
        assert_eq!(
            rgb_get(&mut t).unwrap(),
            RgbState {
                brightness: 200,
                effect: 5,
                speed: 127,
                hue: 10,
                sat: 20,
            }
        );
    }

    #[test]
    fn rgb_set_sends_patch_and_reads_back() {
        let mut t = MockTransport::new(vec![
            vec![0x07, 0x03, 0x01, 200],
            vec![0x07, 0x03, 0x02, 5],
            vec![0x07, 0x03, 0x03, 127],
            vec![0x07, 0x03, 0x04, 10, 20],
            vec![0x09, 0x03],
            vec![0x08, 0x03, 0x01, 200],
            vec![0x08, 0x03, 0x02, 5],
            vec![0x08, 0x03, 0x03, 127],
            vec![0x08, 0x03, 0x04, 10, 20],
        ]);
        let patch = RgbPatch {
            brightness: Some(200),
            effect: Some(5),
            speed: Some(127),
            hue: Some(10),
            sat: Some(20),
            save: Some(true),
        };
        let state = rgb_set(&mut t, &patch).unwrap();
        assert_eq!(state.brightness, 200);
        assert_eq!(state.hue, 10);
        assert_eq!(
            t.sent,
            vec![
                vec![0x07, 0x03, 0x01, 200],
                vec![0x07, 0x03, 0x02, 5],
                vec![0x07, 0x03, 0x03, 127],
                vec![0x07, 0x03, 0x04, 10, 20],
                vec![0x09, 0x03],
                vec![0x08, 0x03, 0x01],
                vec![0x08, 0x03, 0x02],
                vec![0x08, 0x03, 0x03],
                vec![0x08, 0x03, 0x04],
            ]
        );
    }

    #[test]
    fn battery_parses_percent_and_voltage() {
        let mut t = MockTransport::new(vec![
            vec![0x08, 0x00, 0x01, 87],
            vec![0x08, 0x00, 0x02, 0x3c, 0x0f],
        ]);
        assert_eq!(
            battery(&mut t).unwrap(),
            Battery {
                percent: 87,
                millivolts: 3900,
                available: true,
                source: "VIA".into(),
            }
        );
        assert_eq!(
            t.sent,
            vec![vec![0x08, 0x00, 0x01], vec![0x08, 0x00, 0x02]]
        );
    }

    #[test]
    fn battery_unsupported_is_reported_unavailable() {
        let mut t = MockTransport::new(vec![vec![0xff, 0x00, 0x01]]);
        let b = battery(&mut t).unwrap();
        assert!(!b.available);
        assert_eq!(b.source, "unsupported");
    }
}
