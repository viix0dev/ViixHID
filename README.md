# ViixHID

My research notes and tools for reverse-engineering gaming-mouse USB HID
protocols: reverse-engineered protocol notes per vendor, plus the scripts used
to capture and decode the traffic. Findings are contributed to the open-source
OpenMouse project.

## Layout

```
tools/dumper/         dumper: prints every HID input report a device sends (Rust)
tools/sniffer/        sniffer: live view of the reports between a device and its vendor app (Rust)
tools/web/            HIDScope: the dumper in the browser over WebHID, with byte diffs and decoders (TypeScript)
tools/capture/        USBPcap capture + analysis scripts (vendor-independent)
vendors/attackshark/  Attack Shark protocol notes, captures and device tools
  x8se/               X8SE protocol, captures, x8se_dpi.py and offline tests
  x11/                X11 WinUSB driver package (Windows)
  x3/                 X3 draft notes
vendors/logitech/     Logitech notes (G402 DPI button event)
vendors/razer/        Razer notes (DeathAdder V2 Pro DPI button event)
```

## Researched devices

Devices I have captured and documented so far.

| Vendor | Model | Status |
| :--- | :--- | :--- |
| Attack Shark | X8SE | Protocol mapped: DPI stages, active stage, checksum, readback, battery |
| Attack Shark | X11 | Partly mapped: WinUSB driver package |
| Attack Shark | X3 | Draft: captures needed |
| Logitech | G402 | DPI button event (HID++ `0x8100`) |
| Razer | DeathAdder V2 Pro | DPI button event (report `0x05`) and wake marker, confirmed on hardware |

Details per vendor: [attackshark](vendors/attackshark/README.md),
[logitech](vendors/logitech/README.md), [razer](vendors/razer/README.md).

## Dumper

Prints every input report a device sends, to see what a button press does.
Read-only. Download `dumper.exe` from the `latest` release, double-click it and
pick the device. Details: [tools/dumper/](tools/dumper/README.md).

## Sniffer

Shows, live, what the vendor app sends to the mouse and what the mouse answers.
Needs [USBPcap](https://desowin.org/usbpcap/) (installed with Wireshark).
Download `sniffer.exe` from the `latest` release, double-click it and pick the
device. Details: [tools/sniffer/](tools/sniffer/README.md).

## HIDScope (web)

**[hidscope.vercel.app](https://hidscope.vercel.app/)** · [demo without a mouse](https://hidscope.vercel.app/#demo)

The dumper in the browser, nothing to install. Connect a mouse over WebHID,
press a button, and see which bytes changed since the previous report, decoded
where the protocol is mapped here. Chrome or Edge on desktop. Details:
[tools/web/](tools/web/README.md).

## Capture tools

Python 3, stdlib only. Windows with [USBPcap](https://desowin.org/usbpcap/)
(installed with Wireshark). Run from `tools/capture/`.

```bash
python Wiremouse.py                                   # GUI: capture, mark, diff
python analyze_capture.py capture.pcapng [capture.markers.json] [--window 1.5]
```

Details: [tools/capture/README.md](tools/capture/README.md).

## Device tools

```bash
pip install hidapi
cd vendors/attackshark/x8se
python x8se_dpi.py --list | --get | --battery | --watch
python x8se_dpi.py --set-stage 2 1600 --dry-run
python test_protocol.py        # offline, no mouse needed
```

All flags: `python x8se_dpi.py --help`.

## Builds

`.github/workflows/build-exe.yml` builds `x8se_dpi.exe` and `Wiremouse.exe` with
PyInstaller, and `dumper.exe` and `sniffer.exe` with Cargo, on every push to `main` and publishes them to the `latest` release.

## Credits

- **Attack Shark X11 protocol:** reverse-engineered by
  [HarukaYamamoto0](https://github.com/HarukaYamamoto0) in
  [attack-shark-x11-driver](https://github.com/HarukaYamamoto0/attack-shark-x11-driver).

## License

MIT, see [LICENSE](LICENSE). The X11 protocol data keeps its own MIT notice, included there.
