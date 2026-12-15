# sniffer

Shows, live, the HID reports going between a USB device and the software
talking to it: what the vendor app (Synapse, G HUB, …) sends to the mouse and
what the mouse answers. Use it to map a setting: change it in the vendor app and
watch which bytes go out.

It only listens: it never sends anything to the device.

## Needs

[USBPcap](https://desowin.org/usbpcap/). The easy way is to install Wireshark
and tick "USBPcap" in its setup, then reboot once.

## Use

1. Close other mouse apps except the vendor app you're watching, so their
   traffic doesn't mix in.
2. Run `sniffer.exe` (double-click). It lists the USB devices; type the number
   of your mouse and press Enter.
3. Accept the admin prompt: USBPcap needs it to record USB traffic.
4. Change one setting in the vendor app, wait a second, change the next.
5. Press Enter to stop. Everything shown is also saved to `sniff-<time>.txt`
   next to `sniffer.exe`.

Output:

```
[   0.700s] dev 6   app → mouse  interrupt out ep1: 10 4c 02 00 01 08 (+58 × 00)
[   0.701s] dev 6   mouse → app  interrupt in  ep1: 10 4c 02 00 01 08 (+58 × 00)
[   3.120s] dev 3   app → mouse  SET_REPORT feature 00: 00 1f 00 00 00 06 04 05 …
[   3.221s] dev 3   mouse → app  GET_REPORT feature 00 reply: 02 1f 00 00 00 06 …
 time        │       │            └ how it was sent, report type and id
             │       └ direction
             └ USB address
```

- `SET_REPORT` / `GET_REPORT`: settings sent over the control channel (Razer).
- `interrupt out` / `interrupt in`: settings sent over the data line (Logitech
  HID++, Attack Shark and many others).
- `(+58 × 00)`: that many zero bytes at the end, folded.
- Mouse movement streams many reports a second, so after 10 in one second a
  stream is hidden, with one line saying so. `sniffer.exe --all` shows it.

Which program sent a report can't be told from USB; every app talking to the
mouse shows up, which is why step 1 matters.

## Saved captures

`sniffer.exe capture.pcap` decodes a `.pcap` that USBPcapCMD or Wiremouse
saved. For a Wireshark `.pcapng`, save it as `.pcap` first.
