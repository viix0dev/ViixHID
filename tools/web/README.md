# HIDScope (web)

The [dumper](../dumper/) in the browser: prints every input report a device
sends, over WebHID, with nothing to install. Use it to see what a button press
(DPI button, etc.) sends.

It only reads: it never writes to the device.

**Live: [hidscope.vercel.app](https://hidscope.vercel.app/)**

[hidscope.vercel.app/#demo](https://hidscope.vercel.app/#demo) replays the DeathAdder V2 Pro
capture from [vendors/razer](../../vendors/razer/README.md), no mouse needed.

## Use

1. Open the page in Chrome or Edge on desktop.
2. Click **Connect device** and pick the mouse. Every collection the browser
   lets it open is read.
3. Press the button you're investigating. Each report is one row; bytes that
   changed since the previous report with the same ID are green.
4. Click a row to see its bytes and a before/after table of what changed.
   **Export JSON** saves the session to attach to an issue.

The mouse/keyboard collections never show up: browsers keep them to themselves,
as Windows does for the dumper. Vendor collections, where DPI, battery and
settings live, do. On Linux, reading a device needs a udev rule for its
`hidraw` node.

## Decoders

Reports mapped in [vendors/](../../vendors/) are labelled in the stream:

| Vendor | Model | Decoded |
| :--- | :--- | :--- |
| Razer | DeathAdder V2 Pro | DPI, sleep, wake (report `0x05`) |
| Logitech | G402 | DPI stage, diverted DPI button (HID++ `0x11`) |
| Attack Shark | X8SE, X11 | Battery (report `0x03`) |

They live in [`src/decoders.ts`](src/decoders.ts). When you map a new report,
add its decoder there and the capture to [`src/decoders.test.ts`](src/decoders.test.ts)
in the same commit as the notes.

## Develop

Node 22.18 or later.

```bash
cd tools/web
npm install
npm run dev     # http://localhost:5173
npm test        # decoders against the captures from the vendor notes
npm run build   # type-check and bundle to dist/
```
