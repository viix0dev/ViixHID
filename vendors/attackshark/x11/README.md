# Attack Shark X11

## Credit

The X11 protocol was reverse-engineered by
**[HarukaYamamoto0](https://github.com/HarukaYamamoto0)** in
[attack-shark-x11-driver](https://github.com/HarukaYamamoto0/attack-shark-x11-driver)
(MIT). The protocol data and docs used here come from that project; go there for
the protocol itself.

## What's in this folder

A WinUSB driver package for the X11's configuration interface (interface 2), so
Windows users don't need Zadig to talk to it over raw USB:

| File | What it is |
|---|---|
| `OpenMouse-AttackShark-X11.inf` | Binds Windows' built-in WinUSB driver to interface 2 only |
| `sign-and-install.ps1` | Signs and installs the package |
| `uninstall.ps1` | Removes it; Windows restores the HID driver on reconnect |
| `Driver-Docs.md` | Why it's safe, signing routes, install and removal |

- **Linux:** add a udev rule instead.
- **macOS:** nusb, untested.
