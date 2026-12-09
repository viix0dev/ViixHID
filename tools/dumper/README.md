# dumper

Prints every input report a HID device sends, one line per report, for each of
its collections. Use it to see what a button press (DPI button, etc.) sends.

It only reads: it never writes to the device, and other software keeps working
while it runs.

## Use

1. Close the mouse's vendor software (G HUB, Synapse, …) so its traffic doesn't
   mix in.
2. Run `dumper.exe` (double-click). It lists your devices; type one, e.g.
   `046d:c07e`, and press Enter.
3. Press the button you're investigating and watch the lines.
4. Close the window or Ctrl+C to stop.

From a terminal, to save it: `dumper.exe 046d:c07e > dump.txt`

Output:

```
[  10.892s] if1 0001:0000: 05 02 0c 80 0c 80 00 00 ...
 time        │   └ usage page:usage of the collection
             └ USB interface
```

"Access is denied" on some collections is normal: Windows keeps the
mouse/keyboard ones to itself. Vendor collections still dump.

## Build

```bash
cargo build --release      # target/release/dumper.exe
```
