# Capture tools

Record what a mouse's vendor software sends when you change a setting, then see
exactly which bytes changed.

| File | What it does |
|---|---|
| `Wiremouse.py` | GUI: captures with USBPcap, counts down so you change the setting at a marked moment, then shows the decoded reports and a before/after diff |
| `analyze_capture.py` | Command line: decodes a `.pcap`/`.pcapng` you captured yourself (e.g. in Wireshark) |
| `recorder_config.json` | Your USBPcap interface + `USBPcapCMD.exe` path; Wiremouse.py creates it on first save (not committed) |

Requirements: Windows, [USBPcap](https://desowin.org/usbpcap/) (installed with
Wireshark), Python 3.6+, no extra packages. Run from this folder: the tools read
`recorder_config.json` and write `captures/` relative to it.

## Wiremouse (GUI)

```bash
python Wiremouse.py
```

Or download `Wiremouse.exe` from the `latest` release. Pick the USBPcap
interface, start, change the setting in the vendor software when the countdown
says so, stop. It saves the capture plus a `.markers.json` next to it.

## analyze_capture.py

```bash
python analyze_capture.py capture.pcapng                       # full timeline
python analyze_capture.py capture.pcapng capture.markers.json  # + diff around each marker
python analyze_capture.py capture.pcapng capture.markers.json --window 1.5
```

Prints every HID `GET_REPORT`/`SET_REPORT` transaction (report type, id,
direction, hex) and, with a markers file, the transactions within ±2 s of each
marker (`--window` to change) and which byte offsets changed per report id.

## How it works

USBPcap timestamps are real UTC epoch times, so a timestamp taken on the same
machine lines up directly with the packets: no manual correlation.

USBPcap's `irpId` looks like a transaction id but is a reused kernel pointer,
so it is not used to pair requests with replies. The completion always comes as
the next control-transfer packet on the same device, which is what these tools
rely on (checked by hand against a real X8SE capture).

Unknown vendor reports still print as raw hex; add names to `REQ_NAMES` or your
own decoders in `analyze_capture.py` as you map them.
