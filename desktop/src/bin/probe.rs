//! M0 hardware probe: list paired devices, open the RFCOMM control link, dump frames.
//! `cargo run --bin probe -- [ADDRESS] [HEX] [SECONDS]`

#![allow(unused_imports, dead_code)]

#[path = "../bt.rs"]
mod bt;

use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    eprintln!("probe start");
    let devices = bt::paired();
    eprintln!("paired return: {} devices", devices.len());
    println!("paired devices:");
    for d in &devices {
        println!("  {:012X}  connected={} vendor={}  {}", d.addr, d.connected, d.vendor, d.name);
    }
    let Some(addr) = args.first().and_then(|a| parse_addr(a)) else {
        println!("\nusage: probe ADDRESS [HEX] [SECONDS]");
        return;
    };
    #[cfg(target_os = "macos")]
    for (uuid, channel) in bt::sdp_channels(addr) {
        println!("SDP {:032X} -> {:?}", uuid, channel);
    }
    println!("connecting to {:012X}...", addr);
    let mut link = match bt::connect(addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("connect failed: {e}");
            std::process::exit(1);
        }
    };
    println!("connected");
    if let Some(hex) = args.get(1) {
        match parse_hex(hex) {
            Some(bytes) => {
                println!("TX {:02X?}", bytes);
                if let Err(e) = link.write(&bytes) {
                    eprintln!("write failed: {e}");
                }
            }
            None => eprintln!("bad hex: {hex}"),
        }
    }
    let secs = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8);
    let end = Instant::now() + Duration::from_secs(secs);
    let mut buf = [0u8; 2048];
    while Instant::now() < end {
        match link.read(&mut buf) {
            Ok(0) => {}
            Ok(n) => println!("RX {:02X?}", &buf[..n]),
            Err(e) => {
                println!("link ended: {e}");
                break;
            }
        }
    }
}

fn parse_addr(s: &str) -> Option<u64> {
    let hex: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    (hex.len() == 12).then(|| u64::from_str_radix(&hex, 16).ok()).flatten()
}

fn parse_hex(s: &str) -> Option<Vec<u8>> {
    let hex: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() % 2 != 0 {
        return None;
    }
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok()).collect()
}
