// Decoders for reports mapped in ViixHID (github.com/viix0dev/ViixHID/tree/main/vendors).
// `data` is the report payload WITHOUT the report ID, as WebHID delivers it.

export type Report = { vendorId: number; productId: number; reportId: number; data: ArrayLike<number> }

export const hex = (n: number, width = 2) => n.toString(16).padStart(width, '0')
const be16 = (d: ArrayLike<number>, i: number) => (d[i] << 8) | d[i + 1]

export function decode({ vendorId, productId, reportId, data: d }: Report): string | null {
  // Razer DeathAdder V2 Pro: report 0x05 carries DPI changes and sleep/wake.
  if (vendorId === 0x1532 && reportId === 0x05) {
    if (d[0] === 0x02) {
      const x = be16(d, 1), y = be16(d, 3)
      return x === y ? `DPI ${x}` : `DPI ${x} × ${y}`
    }
    if (d[0] === 0x09 && d[1] === 0x02) return 'sleep'
    if (d[0] === 0x09 && d[1] === 0x03) return 'wake (the next DPI report is a resend, not a press)'
  }

  // Logitech G402: HID++ long report. Feature indexes are per device, so only trust them on the mapped PID.
  if (vendorId === 0x046d && productId === 0xc07e && reportId === 0x11) {
    if (d[1] === 0x0f && d[2] === 0x10) return `DPI stage index ${d[3]} (onboard mode)`
    if (d[1] === 0x10 && d[2] === 0x00 && d[3] === 0x00) return d[4] & 0x40 ? 'DPI button down (diverted by G HUB)' : 'DPI button up (diverted by G HUB)'
  }

  // Attack Shark: battery pushed as 03 <device id> 40 <state> <percent>.
  if (vendorId === 0x1d57 && reportId === 0x03 && d[1] === 0x40) {
    const model = d[0] === 0x02 ? 'X8SE' : d[0] === 0x55 ? 'X11' : null
    if (model) return `${model} battery ${d[3]}% (state 0x${hex(d[2])})`
  }

  return null
}
