//! Shows the HID reports going between a USB device and the software talking to
//! it (vendor app → mouse and back), live, through USBPcap.
//!
//! `sniffer`            pick a device and watch it
//! `sniffer --all`      also show streams that look like movement
//! `sniffer file.pcap`  decode a capture USBPcapCMD saved

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = args.iter().any(|a| a == "--all");
    if let Some(path) = args.iter().find(|a| !a.starts_with("--")) {
        let result = File::open(path).and_then(|f| decode(BufReader::new(f), all, &mut |l| println!("{l}")));
        if let Err(e) = result {
            eprintln!("{path}: {e}");
            std::process::exit(1);
        }
        return;
    }
    if let Err(e) = live(all) {
        eprintln!("{e}");
    }
    wait_for_enter();
}

fn usbpcap_cmd() -> Option<PathBuf> {
    let dir = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    Some(PathBuf::from(dir).join(r"USBPcap\USBPcapCMD.exe")).filter(|p| p.exists())
}

struct Device {
    hub: String,
    address: String,
    name: String,
}

fn live(all: bool) -> Result<(), String> {
    let cmd = usbpcap_cmd().ok_or(
        "USBPcap is not installed. Install Wireshark and tick \"USBPcap\" in its setup, then reboot.",
    )?;
    let devices = list_devices(&cmd);
    if devices.is_empty() {
        return Err("USBPcap found no USB devices. Reboot once after installing it.".into());
    }
    for (i, d) in devices.iter().enumerate() {
        println!("{:>3}) {} [{}] {}", i + 1, d.hub.trim_start_matches(r"\\.\"), d.address, d.name);
    }
    print!("which device (number)? ");
    io::stdout().flush().ok();
    let mut line = String::new();
    io::stdin().read_line(&mut line).ok();
    let device = line
        .trim()
        .parse::<usize>()
        .ok()
        .and_then(|n| devices.get(n.wrapping_sub(1)))
        .ok_or("not a number from the list")?;

    let save = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default()
        .join(format!("sniff-{}.txt", unix_secs()));
    let mut file = BufWriter::new(File::create(&save).map_err(|e| format!("{}: {e}", save.display()))?);

    // USBPcapCMD asks for admin itself (a UAC prompt) and pipes the capture back.
    let mut child = Command::new(&cmd)
        .args(["-d", &device.hub, "--devices", &device.address, "-o", "-"])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not start USBPcapCMD: {e}"))?;
    let stdout = child.stdout.take().expect("stdout is piped");
    println!("\nwatching {} — change settings in the vendor app. Press Enter to stop.", device.name);
    println!("saving to {}\n", save.display());

    let reader = std::thread::spawn(move || {
        let result = decode(BufReader::new(stdout), all, &mut |l| {
            println!("{l}");
            writeln!(file, "{l}").ok();
        });
        file.flush().ok();
        result
    });
    io::stdin().read_line(&mut String::new()).ok();
    child.kill().ok();
    child.wait().ok();
    match reader.join() {
        Ok(Err(e)) if e.kind() != io::ErrorKind::UnexpectedEof => println!("capture stopped: {e}"),
        _ => {}
    }
    println!("\nsaved to {}", save.display());
    Ok(())
}

/// Every device on every USBPcap root hub, from USBPcapCMD's own listing
/// (the one Wireshark shows), named by its most telling child entry.
fn list_devices(cmd: &PathBuf) -> Vec<Device> {
    let run = |args: &[&str]| {
        Command::new(cmd)
            .args(args)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    let mut devices = Vec::new();
    for hub in run(&["--extcap-interfaces"]).lines().filter_map(|l| field(l, "value")) {
        let config = run(&["--extcap-config", "--extcap-interface", hub]);
        let entries: Vec<(&str, &str)> = config
            .lines()
            .filter(|l| l.starts_with("value {arg=99}"))
            .filter_map(|l| Some((field(l, "value")?, field(l, "display")?)))
            .collect();
        for (address, display) in entries.iter().filter(|(v, _)| !v.contains('_')) {
            if display.contains("Hub") {
                continue;
            }
            let children: Vec<&str> = entries
                .iter()
                .filter(|(v, _)| v.starts_with(&format!("{address}_")))
                .map(|(_, d)| *d)
                .collect();
            devices.push(Device { hub: hub.to_string(), address: address.to_string(), name: device_name(display, &children) });
        }
    }
    devices
}

fn device_name(display: &str, children: &[&str]) -> String {
    let generic = |d: &str| d == "USB Input Device" || d.starts_with("HID") || d.starts_with("USB ");
    if let Some(named) = children.iter().find(|d| !generic(d)) {
        return named.to_string();
    }
    let kinds: Vec<&str> = ["keyboard", "mouse"]
        .into_iter()
        .filter(|k| children.iter().any(|d| d.to_lowercase().contains(k)))
        .collect();
    let name = display.trim_start_matches(|c: char| c == '[' || c.is_ascii_digit() || c == ']' || c == ' ');
    if kinds.is_empty() { name.to_string() } else { format!("{name} ({})", kinds.join(", ")) }
}

/// `{key=value}` out of an extcap line.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let start = line.find(&format!("{{{key}="))? + key.len() + 2;
    Some(&line[start..start + line[start..].find('}')?])
}

/// A control request whose data or reply is still to come.
struct Pending {
    label: String,
    write: bool,
}

/// Reads a USBPcap pcap stream and emits one line per HID report.
fn decode(mut r: impl Read, all: bool, emit: &mut dyn FnMut(String)) -> io::Result<()> {
    let mut header = [0u8; 24];
    r.read_exact(&mut header)?;
    if header[..4] != [0xd4, 0xc3, 0xb2, 0xa1] {
        return Err(io::Error::other("not a .pcap file (for .pcapng, save it as .pcap in Wireshark)"));
    }
    if u32_at(&header, 20) != 249 {
        return Err(io::Error::other("not a USBPcap capture"));
    }
    let mut pending = HashMap::new();
    // Per (device, endpoint, first byte): (second it started, reports in it, hidden).
    let mut streams: HashMap<(u16, u8, u8), (f64, u32, bool)> = HashMap::new();
    let mut t0 = None;
    loop {
        let mut record = [0u8; 16];
        match r.read_exact(&mut record) {
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            other => other?,
        }
        let ts = u32_at(&record, 0) as u64 * 1_000_000 + u32_at(&record, 4) as u64;
        let mut packet = vec![0; u32_at(&record, 8) as usize];
        r.read_exact(&mut packet)?;
        let t = (ts - *t0.get_or_insert(ts)) as f64 / 1e6;
        let Some(Line { device, text, stream }) = describe(&packet, &mut pending) else { continue };
        if let (Some((endpoint, first)), false) = (stream, all) {
            // Movement and clicks stream many reports a second; settings replies don't.
            let (start, count, hidden) = streams.entry((device, endpoint, first)).or_insert((t, 0, false));
            if *hidden {
                continue;
            }
            if t - *start >= 1.0 {
                (*start, *count) = (t, 0);
            }
            *count += 1;
            if *count > MOVEMENT_PER_SECOND {
                *hidden = true;
                emit(format!("[{t:8.3}s] dev {device:<3} (ep{endpoint} reports starting {first:02x} look like movement; hiding them, --all shows them)"));
                continue;
            }
        }
        emit(format!("[{t:8.3}s] dev {device:<3} {text}"));
    }
}

const MOVEMENT_PER_SECOND: u32 = 10;

struct Line {
    device: u16,
    text: String,
    /// Mouse-to-app interrupt reports: (endpoint, first byte), for the movement filter.
    stream: Option<(u8, u8)>,
}

/// One USBPcap packet → a line, or None for what isn't a HID report.
fn describe(p: &[u8], pending: &mut HashMap<u16, Pending>) -> Option<Line> {
    let line = |device, text| Some(Line { device, text, stream: None });
    if p.len() < 27 {
        return None;
    }
    let header_len = u16::from_le_bytes([p[0], p[1]]) as usize;
    let status = u32_at(p, 10);
    let from_device = p[16] & 1 != 0;
    let device = u16::from_le_bytes([p[19], p[20]]);
    let endpoint = p[21];
    let transfer = p[22];
    let data_len = u32_at(p, 23) as usize;
    let data = p.get(header_len..(header_len + data_len).min(p.len()))?;

    match transfer {
        // Interrupt: OUT carries data on the way down, IN on the way back.
        1 if !data.is_empty() => {
            let n = endpoint & 0x7f;
            if endpoint & 0x80 == 0 && !from_device {
                line(device, format!("app → mouse  interrupt out ep{n}: {}", hex(data)))
            } else if endpoint & 0x80 != 0 && from_device {
                Some(Line { device, text: format!("mouse → app  interrupt in  ep{n}: {}", hex(data)), stream: Some((n, data[0])) })
            } else {
                None
            }
        }
        2 => {
            let setup = !from_device && header_len >= 28 && p[27] == 0 && data.len() >= 8;
            if setup {
                pending.remove(&device);
                let (request_type, request) = (data[0], data[1]);
                let value = u16::from_le_bytes([data[2], data[3]]);
                let index = u16::from_le_bytes([data[4], data[5]]);
                let length = u16::from_le_bytes([data[6], data[7]]);
                let label = match (request_type & 0x60, request) {
                    (0x20, 0x09 | 0x01) => format!(
                        "{} {} {:02x}",
                        if request == 0x09 { "SET_REPORT" } else { "GET_REPORT" },
                        ["?", "input", "output", "feature"].get((value >> 8) as usize).unwrap_or(&"?"),
                        value & 0xff
                    ),
                    (0x40, _) => format!("vendor request {request:02x} value {value:04x} index {index:04x}"),
                    _ => return None, // descriptors, SET_IDLE and other housekeeping
                };
                let write = request_type & 0x80 == 0;
                if write && (data.len() > 8 || length == 0) {
                    return line(device, format!("app → mouse  {label}: {}", hex(&data[8..])));
                }
                pending.insert(device, Pending { label, write });
                return None;
            }
            let wait = pending.get(&device)?;
            if wait.write && !from_device && !data.is_empty() {
                let Pending { label, .. } = pending.remove(&device)?;
                line(device, format!("app → mouse  {label}: {}", hex(data)))
            } else if !wait.write && from_device && (status != 0 || !data.is_empty()) {
                let Pending { label, .. } = pending.remove(&device)?;
                line(device, if status != 0 {
                    format!("mouse → app  {label} failed (status {status:08x})")
                } else {
                    format!("mouse → app  {label} reply: {}", hex(data))
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Hex bytes with the trailing zeros folded, so 90-byte reports stay readable.
fn hex(bytes: &[u8]) -> String {
    let end = bytes.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
    let mut s = bytes[..end].iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ");
    if end < bytes.len() {
        s += &format!("{}(+{} × 00)", if end > 0 { " " } else { "" }, bytes.len() - end);
    }
    s
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn unix_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn wait_for_enter() {
    println!("\npress Enter to close");
    io::stdin().read_line(&mut String::new()).ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A USBPcap packet: 27-byte header (28 with the control stage byte) + data.
    fn packet(from_device: bool, endpoint: u8, transfer: u8, stage: Option<u8>, status: u32, data: &[u8]) -> Vec<u8> {
        let header_len = if stage.is_some() { 28u16 } else { 27 };
        let mut p = header_len.to_le_bytes().to_vec();
        p.extend([0u8; 8]); // irp id
        p.extend(status.to_le_bytes());
        p.extend([0u8; 2]); // URB function
        p.push(from_device as u8);
        p.extend(1u16.to_le_bytes()); // bus
        p.extend(5u16.to_le_bytes()); // device
        p.push(endpoint);
        p.push(transfer);
        p.extend((data.len() as u32).to_le_bytes());
        p.extend(stage);
        p.extend(data);
        p
    }

    fn lines(packets: &[Vec<u8>]) -> Vec<String> {
        let mut pending = HashMap::new();
        packets.iter().filter_map(|p| describe(p, &mut pending)).map(|l| l.text).collect()
    }

    /// The packets as a pcap stream, one every `gap` seconds, through `decode`.
    fn decoded(packets: &[Vec<u8>], gap: f64, all: bool) -> Vec<String> {
        let mut pcap = vec![0xd4, 0xc3, 0xb2, 0xa1];
        pcap.extend([0u8; 16]);
        pcap.extend(249u32.to_le_bytes());
        for (i, p) in packets.iter().enumerate() {
            let us = (i as f64 * gap * 1e6) as u64;
            pcap.extend(((us / 1_000_000) as u32).to_le_bytes());
            pcap.extend(((us % 1_000_000) as u32).to_le_bytes());
            pcap.extend((p.len() as u32).to_le_bytes());
            pcap.extend((p.len() as u32).to_le_bytes());
            pcap.extend(p);
        }
        let mut out = Vec::new();
        decode(&pcap[..], all, &mut |l| out.push(l)).unwrap();
        out
    }

    #[test]
    fn hides_streams_that_look_like_movement() {
        let movement: Vec<_> = (0..30).map(|_| packet(true, 0x82, 1, None, 0, &[0x01, 0x05])).collect();
        let fast = decoded(&movement, 0.004, false);
        assert_eq!(fast.len(), 11);
        assert!(fast[10].contains("look like movement"));
        assert_eq!(decoded(&movement, 0.004, true).len(), 30);
        assert_eq!(decoded(&movement, 0.5, false).len(), 30); // a slow stream is not movement
    }

    #[test]
    fn decodes_both_directions() {
        let set = [0x21, 0x09, 0x00, 0x03, 0x00, 0x00, 0x04, 0x00, 0x00, 0x1f, 0x04, 0x05];
        let get = [0xa1, 0x01, 0x00, 0x03, 0x00, 0x00, 0x04, 0x00];
        let got = lines(
            &[
                packet(false, 0x00, 2, Some(0), 0, &set),                  // SET_REPORT with its data
                packet(true, 0x80, 2, Some(3), 0, &[]),                    // its completion
                packet(false, 0x80, 2, Some(0), 0, &get),                  // GET_REPORT
                packet(true, 0x80, 2, Some(3), 0, &[0x02, 0x1f, 0, 0]),    // its reply
                packet(true, 0x82, 1, None, 0, &[0x05, 0x02, 0x06, 0x40]), // vendor input
                packet(false, 0x03, 1, None, 0, &[0x11, 0xff, 0x0f]),      // interrupt out
                packet(false, 0x80, 2, Some(0), 0, &[0x80, 0x06, 0, 1, 0, 0, 18, 0]), // descriptor, skipped
            ],
        );
        assert_eq!(
            got,
            [
                "app → mouse  SET_REPORT feature 00: 00 1f 04 05",
                "mouse → app  GET_REPORT feature 00 reply: 02 1f (+2 × 00)",
                "mouse → app  interrupt in  ep2: 05 02 06 40",
                "app → mouse  interrupt out ep3: 11 ff 0f",
            ]
        );
    }

    #[test]
    fn write_data_in_a_separate_stage_and_failed_reads() {
        let set = [0x21, 0x09, 0x00, 0x02, 0x01, 0x00, 0x02, 0x00];
        let get = [0xa1, 0x01, 0x05, 0x03, 0x01, 0x00, 0x10, 0x00];
        let got = lines(
            &[
                packet(false, 0x00, 2, Some(0), 0, &set),
                packet(false, 0x00, 2, Some(1), 0, &[0xaa, 0xbb]),
                packet(false, 0x80, 2, Some(0), 0, &get),
                packet(true, 0x80, 2, Some(3), 0xc000_0004, &[]),
            ],
        );
        assert_eq!(got, ["app → mouse  SET_REPORT output 00: aa bb", "mouse → app  GET_REPORT feature 05 failed (status c0000004)"]);
    }

    #[test]
    fn names_devices_and_reads_extcap_fields() {
        let line = r"value {arg=99}{value=2_1}{display=G325 LIGHTSPEED - Wireless Mode}{enabled=false}{parent=2}";
        assert_eq!(field(line, "value"), Some("2_1"));
        assert_eq!(field(line, "display"), Some("G325 LIGHTSPEED - Wireless Mode"));
        assert_eq!(device_name("[2] USB Composite Device", &["G325 LIGHTSPEED - Wireless Mode", "USB Input Device"]), "G325 LIGHTSPEED - Wireless Mode");
        assert_eq!(
            device_name("[3] USB Composite Device", &["USB Input Device", "HID Keyboard Device", "HID-compliant mouse"]),
            "USB Composite Device (keyboard, mouse)"
        );
    }
}
