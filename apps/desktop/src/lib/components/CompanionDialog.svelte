<script lang="ts">
  import { app } from '../app.svelte'
  import { api, errText, type Manifest } from '../api'
  import Modal from './Modal.svelte'

  let { themeId, onclose }: { themeId: string; onclose: () => void } = $props()
  let code = $state('')
  let busy = $state(false)
  let msg = $state<string | null>(null)
  let problem = $state<string | null>(null)
  let createRestorePoint = $state(true)
  let lastCompanion = $state<Manifest | null>(null)

  const cap = $derived(app.cap('companion.theme_management'))
  const connected = $derived(app.cap('companion.connected')?.status === 'available')
  const sim = $derived(app.connection?.simulated ?? false)
  const honesty =
    'Restores PS4 Studio companion themes only. It does not change the official PS4 home screen or system software.'

  async function refreshLast() {
    const list = (await app.run(api.backupList)) ?? []
    lastCompanion =
      list.find((m) => m.items.some((i) => i.category === 'companion_theme')) ?? null
  }

  async function connect() {
    busy = true; problem = null; msg = null
    try {
      app.connection = await api.companionConnect(code.trim())
      await refreshLast()
    } catch (e) { problem = errText(e) }
    busy = false
  }
  async function send() {
    busy = true; problem = null; msg = null
    try {
      const r = await api.companionSendTheme(themeId, createRestorePoint)
      msg = r.backup_id
        ? `Theme sent. Restore point saved as ${r.backup_id} (see Backups).`
        : 'Theme sent. The companion stored it (no restore point).'
      await refreshLast()
    } catch (e) { problem = errText(e) }
    busy = false
  }
  async function restoreLast() {
    if (!lastCompanion) return
    busy = true; problem = null; msg = null
    try {
      msg = await api.companionRestoreBackup(lastCompanion.id)
      await refreshLast()
    } catch (e) { problem = errText(e) }
    busy = false
  }
  async function leave() {
    try { app.connection = await api.companionDisconnect() } catch (e) { problem = errText(e); return }
    onclose()
  }
</script>

<Modal title="Send theme to the PS4 Studio companion" onclose={onclose}>
  <p>The companion is a separate homebrew app that you run on a console with an existing homebrew environment. Themes you send are only used inside that app. They do <b>not</b> change the official PS4 home screen.</p>
  <p class="warn" role="note">This link is authenticated but <b>not encrypted</b>. Pair only on a network you trust.</p>

  {#if !connected}
    <label>Pairing code shown on your TV
      <input bind:value={code} inputmode="numeric" maxlength="8" placeholder="8 digits" autocomplete="off" />
    </label>
    {#if sim}<p class="hint">Simulator: the simulated “TV” shows the code <code>24681357</code>.</p>{/if}
    {#if cap?.reason && cap.status !== 'available'}<p class="hint">{cap.reason}</p>{/if}
  {:else}
    <p class="ok">Connected and paired. {cap?.evidence}</p>
    <label class="check">
      <input type="checkbox" bind:checked={createRestorePoint} />
      Create a restore point first (recommended)
    </label>
    {#if !createRestorePoint}
      <p class="warn" role="note">Without a restore point you cannot put the companion’s previous themes back from this send.</p>
    {/if}
    <p class="hint">{honesty}</p>
    {#if lastCompanion}
      <p class="hint">Latest companion snapshot: <code>{lastCompanion.id}</code> — {lastCompanion.label}</p>
    {/if}
  {/if}
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  {#if msg}<p class="ok" role="status">{msg}</p>{/if}

  {#snippet footer()}
    {#if connected}
      <button onclick={leave}>Disconnect and close</button>
      {#if lastCompanion}
        <button onclick={restoreLast} disabled={busy || cap?.status !== 'available'} title={honesty}>Restore last snapshot…</button>
      {/if}
      <button class="primary" onclick={send} disabled={busy || cap?.status !== 'available'}>{busy ? 'Working…' : 'Send theme'}</button>
    {:else}<button onclick={onclose}>Close</button>
      <button class="primary" onclick={connect} disabled={busy || code.trim().length !== 8}>{busy ? 'Pairing…' : 'Pair'}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  label { display: grid; gap: 4px; }
  label.check { display: flex; gap: 8px; align-items: flex-start; margin-top: 12px; }
  .warn { color: var(--warn); border: 1px solid var(--warn); border-radius: var(--radius-sm); padding: 8px 12px; font-size: 12px; }
  .hint { color: var(--text-muted); font-size: 12px; } .ok { color: var(--ok); } .bad { color: var(--bad); } code { font-family: var(--mono); }
</style>
