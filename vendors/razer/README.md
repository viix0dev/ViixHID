# Razer

## DeathAdder V2 Pro (`1532:007d` receiver, `1532:007c` wired)

### DPI button event

When the DPI button changes the DPI, the mouse sends input report `0x05` on
interface 1, collection `0001:0000`, with the new value:

```
05 02 0c 80 0c 80 00 00 00 00 00 00 00 00 00 00
│  │  └─X─┘ └─Y─┘
│  └ 0x02 = DPI changed
└ report 0x05
```

X and Y are big-endian 16-bit DPI values:

| Bytes | DPI |
| :--- | :--- |
| `01 90` | 400 |
| `03 20` | 800 |
| `06 40` | 1600 |
| `0c 80` | 3200 |
| `19 00` | 6400 |

Notes:

- The report carries the DPI itself, so nothing has to be read afterwards.
- At the lowest stage, pressing again resends the same value (`01 90`
  repeated), so the same DPI twice in a row can be a real press.
- Captured with Synapse closed. In Razer's "driver mode" (set by Synapse) the
  DPI button stops changing the DPI on its own, so the reports may differ.

### Sleep and wake

The same report `0x05` marks sleep and wake. On waking, the mouse resends its
current DPI about 10 ms later, with no button pressed:

```
[  61.321s] 000c:0001: 02 00 00 00 ...              consumer keys released
[  61.322s] 0001:0000: 05 09 02 01 00 ...           went to sleep
[  95.449s] 0001:0000: 05 09 03 01 00 ...           woke up
[  95.458s] 0001:0000: 05 02 06 40 06 40 00 ...     DPI resent (1600), not a press
[  96.234s] 0001:0000: 05 0c 00 00 00 ...           unknown, seen once after waking
```

To tell a real press from a wake, ignore the first `05 02` that arrives
shortly after `05 09 03`. The same pattern showed up in both cycles captured.
Sleep and wake are read from the timing; the capture had no notes on what was
done.

Captured on the 2.4 GHz receiver with [`tools/dumper`](../../tools/dumper/).
