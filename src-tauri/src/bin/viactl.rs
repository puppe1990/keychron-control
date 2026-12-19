#[path = "../protocol.rs"]
mod protocol;

#[path = "../via.rs"]
mod via;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let result: Result<String, String> = match args.get(1).map(String::as_str) {
        Some("status") => via::protocol_version().map(|v| {
            let layers = via::layer_count().unwrap_or(0);
            format!("protocol=v{v} layers={layers}")
        }),
        Some("rgb") => via::rgb_get().map(|s| format!("{s:?}")),
        Some("effect") if args.len() == 3 => args[2]
            .parse::<u8>()
            .map_err(|_| "efeito inválido".to_string())
            .and_then(|effect| {
                via::rgb_set(&via::RgbPatch {
                    effect: Some(effect),
                    ..Default::default()
                })
            })
            .map(|s| format!("{s:?}")),
        Some("leds") => (0..84u8)
            .step_by(9)
            .map(|start| via::led_colors(start).map(|leds| (start, leds)))
            .collect::<Result<Vec<_>, String>>()
            .map(|chunks| {
                let mut lines = Vec::new();
                for (start, leds) in chunks {
                    for (n, c) in leds.iter().enumerate() {
                        let idx = start + n as u8;
                        if idx >= 84 {
                            break;
                        }
                        lines.push(format!("{idx:02}: {:02x}{:02x}{:02x}", c[0], c[1], c[2]));
                    }
                }
                lines.join("\n")
            }),
        Some("save") => via::rgb_set(&via::RgbPatch {
            save: Some(true),
            ..Default::default()
        })
        .map(|s| format!("{s:?}")),
        Some("color") if args.len() == 4 => {
            let hue = args[2].parse::<u8>();
            let sat = args[3].parse::<u8>();
            match (hue, sat) {
                (Ok(hue), Ok(sat)) => via::rgb_set(&via::RgbPatch {
                    hue: Some(hue),
                    sat: Some(sat),
                    ..Default::default()
                })
                .map(|s| format!("{s:?}")),
                _ => Err("hue/sat inválidos".into()),
            }
        }
        Some("drivers") => via::driver_ids().map(|d| {
            format!(
                "driver0 (0x77): status={} id=0x{:02x}\ndriver1 (0x74): status={} id=0x{:02x}",
                d.status1, d.id1, d.status2, d.id2
            )
        }),
        Some("pwm") if args.len() == 3 => args[2]
            .parse::<u8>()
            .map_err(|_| "índice inválido".to_string())
            .and_then(|index| via::pwm_read(index))
            .map(|p| {
                format!(
                    "status={:?} actual={:02x}{:02x}{:02x} buffer={:02x}{:02x}{:02x}",
                    p.status,
                    p.actual[0],
                    p.actual[1],
                    p.actual[2],
                    p.buffer[0],
                    p.buffer[1],
                    p.buffer[2]
                )
            }),
        Some("battery") => via::battery().map(|b| format!("{b:?}")),
        Some("key") if args.len() == 5 => {
            let l = args[2].parse().unwrap_or(0);
            let r = args[3].parse().unwrap_or(0);
            let c = args[4].parse().unwrap_or(0);
            via::get_keycode(l, r, c).map(|k| format!("0x{k:04x}"))
        }
        Some("dump") if args.len() == 3 => {
            let layer = args[2].parse().unwrap_or(0);
            via::dump_keymap(layer).map(|rows| {
                rows.iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let vals: Vec<String> =
                            row.iter().map(|k| format!("{k:04x}")).collect();
                        format!("{i}: {}", vals.join(" "))
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
        }
        _ => Err("uso: viactl status|rgb|effect <n>|color <hue> <sat>|save|leds|drivers|pwm <index>|battery|key <layer> <row> <col>|dump <layer>".into()),
    };

    match result {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
