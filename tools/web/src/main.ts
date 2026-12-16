import './style.css'
import { decode, hex } from './decoders.ts'

type Entry = {
  seq: number; t: number; dev: number; reportId: number
  data: number[]; prev: number[] | null; changed: number[]; note: string | null
}

const $ = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T
const MAX_ENTRIES = 50_000 // kept for export
const MAX_ROWS = 500 // shortcut: the list renders the last 500 rows only; add virtual scrolling if people need more

const devices: HIDDevice[] = []
const gone = new Set<HIDDevice>()
const entries: Entry[] = []
const last = new Map<string, number[]>() // "dev:reportId" -> previous payload
const t0 = performance.now()
let seq = 0
let paused = false
let pending: Entry[] = []
let selected: Entry | null = null

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]!)

function status(msg: string) {
  const el = $('status')
  el.textContent = msg
  el.hidden = !msg
}

function collectionLabel(d: HIDDevice, reportId: number) {
  const c = d.collections.find((c) => c.inputReports?.some((r) => r.reportId === reportId)) ?? d.collections[0]
  return c ? `${hex(c.usagePage ?? 0, 4)}:${hex(c.usage ?? 0, 4)}` : '????:????'
}

function renderDevices() {
  $('device-list').innerHTML = devices.length
    ? devices.map((d, i) => `<li class="${gone.has(d) ? 'gone' : ''}">
        <div class="dev-top"><span class="tag">d${i}</span><strong>${esc(d.productName || 'Unnamed device')}</strong>
          <code>${hex(d.vendorId, 4)}:${hex(d.productId, 4)}</code></div>
        <div class="dev-cols">${gone.has(d) ? 'disconnected' : d.collections.map((c) => `${hex(c.usagePage ?? 0, 4)}:${hex(c.usage ?? 0, 4)}`).join(' · ')}</div>
      </li>`).join('')
    : '<li class="muted">No device connected.</li>'
}

async function connect() {
  if (!('hid' in navigator)) return status('WebHID is not available here. Open this page in Chrome or Edge on desktop.')
  let picked: HIDDevice[]
  try {
    picked = await navigator.hid.requestDevice({ filters: [] })
  } catch (e) {
    return status(`Could not open the device picker: ${(e as Error).message}`)
  }
  if (!picked.length) return
  const failed: string[] = []
  for (const d of picked) {
    if (devices.includes(d) && !gone.has(d)) continue
    try {
      if (!d.opened) await d.open()
    } catch {
      failed.push(collectionLabel(d, -1))
      continue
    }
    d.addEventListener('inputreport', onReport)
    if (gone.delete(d)) continue // reconnected: keep its d<n> slot
    devices.push(d)
  }
  renderDevices()
  status(failed.length ? `Could not open ${failed.join(', ')}: another app may hold it, or the browser protects it.` : '')
}

function onReport(e: HIDInputReportEvent) {
  const dev = devices.indexOf(e.device)
  const data = Array.from(new Uint8Array(e.data.buffer, e.data.byteOffset, e.data.byteLength))
  const key = `${dev}:${e.reportId}`
  const prev = last.get(key) ?? null
  const changed = prev ? data.flatMap((b, i) => (b !== prev[i] ? [i] : [])) : []
  last.set(key, data)
  const note = decode({ vendorId: e.device.vendorId, productId: e.device.productId, reportId: e.reportId, data })
  const entry: Entry = { seq: seq++, t: e.timeStamp - t0, dev, reportId: e.reportId, data, prev, changed, note }
  if (entries.length >= MAX_ENTRIES) entries.shift()
  entries.push(entry)
  if (paused) return
  pending.push(entry)
  if (pending.length === 1) requestAnimationFrame(flush) // one DOM write per frame, however fast reports arrive
}

const bytesHtml = (en: Entry) =>
  en.data.map((b, i) => `<i class="${en.changed.includes(i) ? 'chg' : b === 0 ? 'zero' : ''}">${hex(b)}</i>`).join('')

function flush() {
  const batch = pending
  pending = []
  if (!batch.length) return
  const log = $('log')
  const html = batch.reverse().map((en) => `<li><button class="row" data-seq="${en.seq}">
      <span>${(en.t / 1000).toFixed(3)}</span><span class="tag">d${en.dev}</span>
      <span class="dim">${collectionLabel(devices[en.dev], en.reportId)}</span><span>${hex(en.reportId)}</span>
      <span class="dim">${en.data.length}</span><span class="data">${bytesHtml(en)}</span>
      <span class="note">${en.note ?? ''}</span></button></li>`).join('')
  log.insertAdjacentHTML('afterbegin', html)
  while (log.childElementCount > MAX_ROWS) log.lastElementChild!.remove()
  $('empty').hidden = true
  $('count').textContent = `${entries.length.toLocaleString()} reports`
  if (!selected) renderInspector(batch[0])
}

function renderInspector(en: Entry | null) {
  $('insp-mode').textContent = selected ? 'selected' : 'latest'
  const box = $('inspector')
  if (!en) return void (box.innerHTML = '<p class="muted">Reports show up here as they arrive. Click a row to pin one.</p>')
  const d = devices[en.dev]
  const grid = []
  for (let o = 0; o < en.data.length; o += 8) {
    grid.push(`<div class="hx-row"><span class="hx-off">${hex(o)}</span>${en.data.slice(o, o + 8).map((b, i) =>
      `<span class="hx-b ${en.changed.includes(o + i) ? 'chg' : b === 0 ? 'zero' : ''}" title="offset ${o + i} · ${b} · ${b.toString(2).padStart(8, '0')}">${hex(b)}</span>`).join('')}</div>`)
  }
  const fmt = (b: number | undefined) => (b === undefined ? '—' : `${hex(b)} <small>${b}</small>`)
  const diff = !en.prev
    ? '<p class="muted">First report with this ID, nothing to compare.</p>'
    : en.changed.length
      ? `<table class="diff"><thead><tr><th>Offset</th><th>Before</th><th>After</th></tr></thead><tbody>${en.changed
          .map((i) => `<tr><td>${i}</td><td>${fmt(en.prev![i])}</td><td>${fmt(en.data[i])}</td></tr>`).join('')}</tbody></table>`
      : '<p class="muted">Same bytes as the previous report with this ID.</p>'
  box.innerHTML = `
    ${en.note ? `<div class="decoded">${en.note}</div>` : ''}
    <dl class="meta">
      <dt>Device</dt><dd>${esc(d.productName || 'Unnamed')} <span class="dim">d${en.dev}</span></dd>
      <dt>Collection</dt><dd>${collectionLabel(d, en.reportId)}</dd>
      <dt>Report ID</dt><dd>0x${hex(en.reportId)}</dd>
      <dt>Length</dt><dd>${en.data.length} bytes</dd>
      <dt>Time</dt><dd>${(en.t / 1000).toFixed(3)} s</dd>
    </dl>
    <h3>Bytes</h3><div class="hex">${grid.join('')}</div>
    <h3>Changed since previous</h3>${diff}`
}

function exportJson() {
  const session = {
    tool: 'HIDScope',
    exportedAt: new Date().toISOString(),
    devices: devices.map((d, i) => ({
      id: `d${i}`, name: d.productName, vendorId: hex(d.vendorId, 4), productId: hex(d.productId, 4),
      collections: d.collections.map((c) => ({
        usagePage: hex(c.usagePage ?? 0, 4), usage: hex(c.usage ?? 0, 4),
        inputReports: c.inputReports?.map((r) => r.reportId), featureReports: c.featureReports?.map((r) => r.reportId),
      })),
    })),
    reports: entries.map((e) => ({ t: +(e.t / 1000).toFixed(4), dev: `d${e.dev}`, reportId: hex(e.reportId), hex: e.data.map((b) => hex(b)).join(' '), note: e.note })),
  }
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([JSON.stringify(session, null, 2)], { type: 'application/json' }))
  a.download = `hidscope-${Date.now()}.json`
  a.click()
  URL.revokeObjectURL(a.href)
}

// Demo: replays the DeathAdder V2 Pro captures from ViixHID, for visitors without a supported mouse.
let demoDev: HIDDevice | null = null
function demo() {
  if (!demoDev) {
    demoDev = { productName: 'Razer DeathAdder V2 Pro (demo)', vendorId: 0x1532, productId: 0x007d,
      collections: [{ usagePage: 0x0001, usage: 0x0000, inputReports: [{ reportId: 5 }] }] } as unknown as HIDDevice
    devices.push(demoDev)
    renderDevices()
  }
  const script = ['02 03 20 03 20', '02 06 40 06 40', '02 0c 80 0c 80', '02 19 00 19 00', '02 01 90 01 90',
    '09 02 01 00 00', '09 03 01 00 00', '02 01 90 01 90']
  script.forEach((s, i) => setTimeout(() => {
    const data = new Uint8Array(16)
    data.set(s.split(' ').map((b) => parseInt(b, 16)))
    onReport({ device: demoDev, reportId: 5, data: new DataView(data.buffer), timeStamp: performance.now() } as HIDInputReportEvent)
  }, i * 700))
}

function clear() {
  entries.length = 0
  last.clear()
  selected = null
  $('log').innerHTML = ''
  $('empty').hidden = false
  $('count').textContent = '0 reports'
  renderInspector(null)
}

function togglePause(btn: HTMLElement) {
  paused = !paused
  btn.setAttribute('aria-pressed', String(paused))
  btn.textContent = paused ? 'Resume' : 'Pause'
}

// --- Wiring
const actions: Record<string, (btn: HTMLElement) => void> = { connect, demo, clear, export: exportJson, pause: togglePause }
document.addEventListener('click', (e) => {
  const btn = (e.target as HTMLElement).closest<HTMLElement>('[data-action]')
  if (btn) actions[btn.dataset.action!]?.(btn)
})

$('log').addEventListener('click', (e) => {
  const row = (e.target as HTMLElement).closest<HTMLElement>('.row')
  if (!row) return
  $('log').querySelector('.row.sel')?.classList.remove('sel')
  const en = entries.find((x) => x.seq === Number(row.dataset.seq)) ?? null
  selected = selected === en ? null : en // click the pinned row again to follow live reports
  if (selected) row.classList.add('sel')
  renderInspector(selected ?? entries[entries.length - 1] ?? null)
})
document.addEventListener('keydown', (e) => {
  if (e.key !== 'Escape' || !selected) return
  selected = null
  $('log').querySelector('.row.sel')?.classList.remove('sel')
  renderInspector(entries[entries.length - 1] ?? null)
})

if ('hid' in navigator) {
  navigator.hid.addEventListener('disconnect', (e) => {
    if (!devices.includes(e.device)) return
    e.device.removeEventListener('inputreport', onReport)
    gone.add(e.device)
    renderDevices()
  })
} else {
  status('WebHID is not available in this browser, so only the demo works. Use Chrome or Edge on desktop.')
  document.querySelectorAll<HTMLButtonElement>('[data-action="connect"]').forEach((b) => (b.disabled = true))
}

renderDevices()
renderInspector(null)
if (location.hash === '#demo') demo() // shareable link that opens with the demo running
