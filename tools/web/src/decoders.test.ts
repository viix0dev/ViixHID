// Run: npm test. Examples are the captures from the ViixHID vendor notes.
import assert from 'node:assert/strict'
import { decode } from './decoders.ts'

const bytes = (s: string) => s.split(' ').map((b) => parseInt(b, 16))
const r = (vendorId: number, productId: number, reportId: number, data: string) =>
  decode({ vendorId, productId, reportId, data: bytes(data) })

// Razer DeathAdder V2 Pro
assert.equal(r(0x1532, 0x007d, 0x05, '02 0c 80 0c 80 00 00 00'), 'DPI 3200')
assert.equal(r(0x1532, 0x007d, 0x05, '02 01 90 01 90 00'), 'DPI 400')
assert.equal(r(0x1532, 0x007d, 0x05, '02 06 40 03 20 00'), 'DPI 1600 × 800')
assert.equal(r(0x1532, 0x007d, 0x05, '09 02 01 00'), 'sleep')
assert.match(r(0x1532, 0x007d, 0x05, '09 03 01 00')!, /^wake/)
assert.equal(r(0x1532, 0x007d, 0x05, '0c 00 00 00'), null)

// Logitech G402
assert.equal(r(0x046d, 0xc07e, 0x11, 'ff 0f 10 03 00 00'), 'DPI stage index 3 (onboard mode)')
assert.equal(r(0x046d, 0xc07e, 0x11, 'ff 10 00 00 40 00'), 'DPI button down (diverted by G HUB)')
assert.equal(r(0x046d, 0xc07e, 0x11, 'ff 10 00 00 00 00'), 'DPI button up (diverted by G HUB)')
assert.equal(r(0x046d, 0xc08b, 0x11, 'ff 0f 10 03 00 00'), null) // other PIDs: index unknown

// Attack Shark
assert.equal(r(0x1d57, 0x0000, 0x03, '02 40 01 64'), 'X8SE battery 100% (state 0x01)')
assert.equal(r(0x1d57, 0x0000, 0x03, '55 40 00 32'), 'X11 battery 50% (state 0x00)')
assert.equal(r(0x1d57, 0x0000, 0x03, '99 40 00 32'), null)

console.log('decoders: all tests passed')
