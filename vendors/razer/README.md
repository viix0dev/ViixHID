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
- Open question: what the mouse sends when it wakes from sleep (whether it
  resends `05 02` and whether anything marks it as a wake).

Captured on the 2.4 GHz receiver with [`tools/dumper`](../../tools/dumper/).
