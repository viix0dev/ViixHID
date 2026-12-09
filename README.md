# ViixHID

My research notes and tools for reverse-engineering gaming-mouse USB HID
protocols: reverse-engineered protocol notes per vendor, plus the scripts used
to capture and decode the traffic. Findings are contributed to the open-source
OpenMouse project.

## Layout

```
tools/capture/        USBPcap capture + analysis scripts (vendor-independent)
vendors/attackshark/  Attack Shark protocol notes, captures and device tools
  x8se/               X8SE protocol, captures, x8se_dpi.py and offline tests
  x11/                X11 WinUSB driver package (Windows)
  x3/                 X3 draft notes
```

## Supported devices

| Vendor | Model | Status |
| :--- | :--- | :--- |
| Attack Shark | X8SE | Protocol mapped: DPI stages, active stage, checksum, readback, battery |
| Attack Shark | X11 | Partly supported: WinUSB driver package |
| Attack Shark | X3 | Draft: captures needed |

Details per model: [vendors/attackshark/](vendors/attackshark/README.md).

## Capture tools

Python 3, stdlib only. Windows with [USBPcap](https://desowin.org/usbpcap/)
(installed with Wireshark). Run from `tools/capture/`.

```bash
# Mark the moment of each change while Wireshark captures, then decode
python dpi_marker.py [markers.json]
python analyze_capture_v2.py capture.pcapng [markers.json] [--window 1.5]

# One-shot: capture with USBPcapCMD, countdown, stop, auto-analyze
python record_dpi_change.py [--reselect-interface] [--usbpcapcmd PATH]
                            [--capture-args "-d {device} -o {output} -A"]
                            [--wait-after 2.0] [--no-analyze]

# Same as a GUI
python Wiremouse.py
```

Full workflow: [tools/capture/README.md](tools/capture/README.md).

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
PyInstaller on every push to `main` and publishes them to the `latest` release.
