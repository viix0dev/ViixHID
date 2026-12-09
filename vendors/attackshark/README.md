# Attack Shark

Beken-based mice (VID `0x1D57`). Configuration goes over **interface 2** using
HID feature reports; the X8SE and X11 share most of the protocol.

| Model | Connection | Status | Folder |
| :--- | :--- | :--- | :--- |
| X11 | Wired / 2.4G / BT | Partly supported | [x11/](x11/) — WinUSB driver package, [implementation](https://github.com/viix0dev/OpenMouse-Bridge/tree/attackshark-x11-driver) |
| X8SE | Wired / 2.4G | Protocol mapped | [x8se/](x8se/) — DPI + active stage verified, see [PROTOCOL.md](x8se/PROTOCOL.md) |
| X3 | Wired / 2.4G / BT | Draft | [x3/](x3/) — hardware notes only, captures needed |

## X8SE

Protocol: [x8se/PROTOCOL.md](x8se/PROTOCOL.md). Tool: `x8se/x8se_dpi.py`. DPI
stages, the active stage, the checksum and the settings-readback channel are
verified against a real capture and the mouse's own HID report descriptor.

```bash
pip install hidapi
cd x8se

python x8se_dpi.py --list                 # find the device
python x8se_dpi.py --get                  # read the current configuration
python x8se_dpi.py --set-active-stage 3   # switch DPI stage
python x8se_dpi.py --set-stage 2 1600     # set stage 2 to 1600 DPI
python x8se_dpi.py --set-polling 1000     # polling rate (unverified on X8SE)
python x8se_dpi.py --battery              # battery level and charge state
python x8se_dpi.py --watch --timeout 20   # log events live, to map what's left
python x8se_dpi.py --dump 0x0b 8          # dump any feature report
python x8se_dpi.py --restore-hex <hex>    # write back a saved raw profile
```

Add `--dry-run` to any write to print the exact bytes without sending them.

- **Battery** needs no request: the mouse pushes `03 02 40 <state> <percent>`
  onto an interrupt endpoint by itself, which is what `--battery` reads. Device
  ID `0x02` identifies an X8SE (the X11 uses `0x55`).
- **Readback**: unlike the X11, report `0xa0` is a request/poll/fetch channel
  that returns the live configuration, so every write is a read-modify-write
  that preserves the settings it doesn't understand.

Offline tests, no mouse needed (the main one regenerates, byte for byte, the
packet the vendor software sent to change DPI):

```bash
python x8se/test_protocol.py
```

The protocol has **not yet been run against real hardware**. If you own an
X8SE, [x8se/TESTING.md](x8se/TESTING.md) is a step-by-step guide. Most wanted:
whether the DPI button emits an event (`--watch`), and a capture of a
**polling rate** change, the one setting still carried over unverified from the
X11.

## X11

The X11 protocol was reverse-engineered by
[HarukaYamamoto0](https://github.com/HarukaYamamoto0) in
[attack-shark-x11-driver](https://github.com/HarukaYamamoto0/attack-shark-x11-driver);
the data here comes from that project.
[x11/](x11/) holds a WinUSB driver package for interface 2 so Windows users
don't need Zadig: see [x11/Driver-Docs.md](x11/Driver-Docs.md). Linux needs a
udev rule; macOS (nusb) is untested.
