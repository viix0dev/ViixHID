# Logitech

## G402 Hyperion Fury (`046d:c07e`, wired)

### DPI button event

When the DPI button changes stage, the mouse sends an unsolicited HID++ 2.0 long
report on the vendor collection (`ff00:0002`, interface 1):

```
11 ff 0f 10 03 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
│  │  │  │  └ new DPI stage index
│  │  │  └ function 1 << 4 | software id 0  (0 = unsolicited event)
│  │  └ feature index of 0x8100 Onboard Profiles (0x0f on this mouse)
│  └ device index (0xff = wired)
└ report 0x11 (HID++ long)
```

Captured stage bytes: `01`, `02`, `03`. Most likely 0-based (stage 1 = `00`).

Notes:

- The feature index is per device: resolve it with `IRoot.getFeature(0x8100)`,
  don't hard-code `0x0f`.
- The event carries only the stage, not the DPI. Read the DPI afterwards with
  feature `0x2201` (Adjustable DPI) to get the number.
- Only sent in **onboard mode** (no G HUB running). With G HUB running, the
  button is diverted instead: the mouse sends `11 ff 10 00 00 40 …` on press and
  `11 ff 10 00 00 00 …` on release (feature index `0x10`), and G HUB sets the
  DPI itself.

Captured with [`tools/dumper`](../../tools/dumper/).
