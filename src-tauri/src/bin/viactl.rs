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
        _ => Err("uso: viactl status|rgb|battery|key <layer> <row> <col>|dump <layer>".into()),
    };

    match result {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
