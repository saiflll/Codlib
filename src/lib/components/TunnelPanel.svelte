<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { addToast } from "$lib/stores.svelte";

  type TunnelStatus = {
    installed: boolean;
    version: string | null;
    running: boolean;
    pid: number | null;
    config_path: string | null;
    log_tail: string[];
  };

  type IngressRule = { hostname: string; service: string };
  type CfZone = { id: string; name: string };
  type CfIdp = { id: string; name: string; type_name: string };

  let status = $state<TunnelStatus | null>(null);
  let busy = $state(false);
  let statusText = $state("Checking...");

  // Tunnel config form
  let tunnelToken = $state("");
  let dozzleHost = $state("");
  let terminalHost = $state("");
  let dozzleService = $state("http://localhost:8080");
  let terminalService = $state("http://localhost:7681");

  // Cloudflare Access form
  let apiToken = $state("");
  let accountId = $state("");
  let emailDomain = $state("");
  let zones = $state<CfZone[]>([]);
  let idps = $state<CfIdp[]>([]);
  let selectedZone = $state("");
  let selectedIdp = $state("");
  let accessAppName = $state("");
  let cfBusy = $state(false);
  let cfStage = $state("");

  $effect(() => {
    refreshStatus();
  });

  async function refreshStatus() {
    try {
      status = await invoke<TunnelStatus>("tunnel_status");
      statusText = status?.installed
        ? status.running
          ? `Running (pid ${status.pid})`
          : `Installed · ${status.version ?? ""}`
        : "Not installed";
    } catch (e: any) {
      statusText = typeof e === "string" ? e : e.message || "Status failed";
    }
  }

  async function installCloudflared() {
    busy = true;
    try {
      const res = await invoke<string>("tunnel_install");
      addToast(res, "success");
      await refreshStatus();
    } catch (e: any) {
      addToast(`Install failed: ${e}`, "error");
    } finally {
      busy = false;
    }
  }

  async function startTunnel() {
    busy = true;
    try {
      const rules: IngressRule[] = [];
      if (dozzleHost.trim()) rules.push({ hostname: dozzleHost.trim(), service: dozzleService.trim() || "http://localhost:8080" });
      if (terminalHost.trim()) rules.push({ hostname: terminalHost.trim(), service: terminalService.trim() || "http://localhost:7681" });

      const res = await invoke<string>("tunnel_start", {
        token: tunnelToken.trim() ? tunnelToken : null,
        rules: rules.length ? rules : null,
      });
      addToast(res, "success");
      await refreshStatus();
    } catch (e: any) {
      addToast(`Start failed: ${e}`, "error");
    } finally {
      busy = false;
    }
  }

  async function stopTunnel() {
    busy = true;
    try {
      const res = await invoke<string>("tunnel_stop");
      addToast(res, "info");
      await refreshStatus();
    } catch (e: any) {
      addToast(`Stop failed: ${e}`, "error");
    } finally {
      busy = false;
    }
  }

  async function saveConfig() {
    busy = true;
    try {
      const rules: IngressRule[] = [];
      if (dozzleHost.trim()) rules.push({ hostname: dozzleHost.trim(), service: dozzleService.trim() || "http://localhost:8080" });
      if (terminalHost.trim()) rules.push({ hostname: terminalHost.trim(), service: terminalService.trim() || "http://localhost:7681" });
      const path = await invoke<string>("tunnel_save_config", { rules });
      addToast(`Config saved: ${path}`, "success");
      await refreshStatus();
    } catch (e: any) {
      addToast(`Save config failed: ${e}`, "error");
    } finally {
      busy = false;
    }
  }

  async function verifyToken() {
    if (!apiToken.trim()) {
      addToast("Enter a Cloudflare API token first", "error");
      return;
    }
    cfBusy = true;
    cfStage = "Verifying token & loading zones...";
    try {
      zones = await invoke<CfZone[]>("cf_verify_token", { apiToken });
      if (zones.length === 0) {
        addToast("Token valid, but no zones found", "warning");
      } else {
        selectedZone = zones[0].id;
        addToast(`Token valid · ${zones.length} zone(s) found`, "success");
      }
    } catch (e: any) {
      addToast(`Token verification failed: ${e}`, "error");
    } finally {
      cfBusy = false;
      cfStage = "";
    }
  }

  async function loadIdps() {
    if (!apiToken.trim() || !accountId.trim()) {
      addToast("Enter API token and account ID first", "error");
      return;
    }
    cfBusy = true;
    cfStage = "Loading identity providers...";
    try {
      idps = await invoke<CfIdp[]>("cf_list_idps", { apiToken, accountId });
      if (idps.length === 0) {
        addToast("No identity providers found. Add a Google Workspace IDP in the Cloudflare dashboard.", "warning");
      } else {
        selectedIdp = idps[0].id;
        addToast(`${idps.length} identity provider(s) found`, "success");
      }
    } catch (e: any) {
      addToast(`Load IDPs failed: ${e}`, "error");
    } finally {
      cfBusy = false;
      cfStage = "";
    }
  }

  async function setupAccess() {
    if (!apiToken.trim() || !accountId.trim()) {
      addToast("Enter API token and account ID first", "error");
      return;
    }
    if (!selectedZone) {
      addToast("Verify your token to load zones first", "error");
      return;
    }
    if (!accessAppName.trim() || !emailDomain.trim()) {
      addToast("Fill in application name and email domain", "error");
      return;
    }
    cfBusy = true;
    cfStage = "Creating Access application...";
    try {
      const idpIds = selectedIdp ? [selectedIdp] : [];
      const appId = await invoke<string>("cf_create_app", {
        apiToken,
        accountId,
        name: accessAppName.trim(),
        hostname: accessAppName.trim().includes(".") ? accessAppName.trim() : `${accessAppName.trim()}.${zones.find(z => z.id === selectedZone)?.name ?? ""}`,
        zoneId: selectedZone,
        idpIds,
      });
      cfStage = "Creating access policy...";
      await invoke("cf_create_policy", {
        apiToken,
        accountId,
        appId,
        name: "Allow Google Users",
        emailDomain: emailDomain.trim(),
      });
      addToast("Access application + policy created (Google OAuth)", "success");
    } catch (e: any) {
      addToast(`Access setup failed: ${e}`, "error");
    } finally {
      cfBusy = false;
      cfStage = "";
    }
  }

  function logLineClass(line: string) {
    const l = line.toLowerCase();
    if (l.includes("error") || l.includes("failed")) return "log-error";
    if (l.includes("registered tunnel")) return "log-ok";
    return "";
  }
</script>

<div class="tunnel-panel">
  <div class="panel-header">
    <div class="panel-title">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/></svg>
      <span>Cloudflare Tunnel</span>
    </div>
    <button class="icon-btn" onclick={refreshStatus} title="Refresh">
      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M23 4v6h-6M1 20v-6h6"/><path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/></svg>
    </button>
  </div>

  <div class="status-banner" class:running={status?.running}>
    <span class="status-dot"></span>
    <span class="status-text">{statusText}</span>
    {#if status?.config_path}
      <span class="config-path">{status.config_path}</span>
    {/if}
  </div>

  <div class="section">
    <div class="section-title">1 · Install cloudflared</div>
    <button class="action-btn" onclick={installCloudflared} disabled={busy || status?.installed}>
      {status?.installed ? "Installed" : "Install cloudflared"}
    </button>
  </div>

  <div class="section">
    <div class="section-title">2 · Tunnel configuration</div>
    <label class="field-label">Tunnel token (Remote-managed tunnel)</label>
    <input class="text-input" bind:value={tunnelToken} type="password" placeholder="eyJhIjoi..." autocomplete="off" />
    <div class="field-label small">Ingress routes (optional)</div>
    <div class="grid-2">
      <div>
        <label class="field-label tiny">Dozzle hostname</label>
        <input class="text-input" bind:value={dozzleHost} placeholder="dozzle.example.com" />
      </div>
      <div>
        <label class="field-label tiny">Dozzle service</label>
        <input class="text-input" bind:value={dozzleService} />
      </div>
    </div>
    <div class="grid-2">
      <div>
        <label class="field-label tiny">Terminal hostname</label>
        <input class="text-input" bind:value={terminalHost} placeholder="term.example.com" />
      </div>
      <div>
        <label class="field-label tiny">Terminal service</label>
        <input class="text-input" bind:value={terminalService} />
      </div>
    </div>
    <div class="btn-row">
      <button class="action-btn" onclick={startTunnel} disabled={busy || status?.running}>
        <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor"><polygon points="5 3 19 12 5 21 5 3"/></svg>
        Start Tunnel
      </button>
      <button class="action-btn danger" onclick={stopTunnel} disabled={busy || !status?.running}>Stop Tunnel</button>
      <button class="action-btn ghost" onclick={saveConfig} disabled={busy}>Save Config</button>
    </div>
  </div>

  <div class="section">
    <div class="section-title">3 · Cloudflare Access (Google OAuth)</div>
    <label class="field-label">Cloudflare API token (scopes: Zone read, Access apps, Access policies)</label>
    <input class="text-input" bind:value={apiToken} type="password" placeholder="Enter API token" autocomplete="off" />
    <div class="grid-2">
      <div>
        <label class="field-label tiny">Account ID</label>
        <input class="text-input" bind:value={accountId} placeholder="Account ID" />
      </div>
      <div>
        <label class="field-label tiny">Allowed email domain</label>
        <input class="text-input" bind:value={emailDomain} placeholder="gmail.com" />
      </div>
    </div>

    <div class="btn-row">
      <button class="action-btn" onclick={verifyToken} disabled={cfBusy}>Verify Token / Zones</button>
      <button class="action-btn ghost" onclick={loadIdps} disabled={cfBusy}>Load IDPs</button>
    </div>

    {#if zones.length > 0}
      <label class="field-label tiny">Zone</label>
      <select class="text-input" bind:value={selectedZone}>
        {#each zones as z}
          <option value={z.id}>{z.name}</option>
        {/each}
      </select>
    {/if}

    {#if idps.length > 0}
      <label class="field-label tiny">Identity Provider</label>
      <select class="text-input" bind:value={selectedIdp}>
        {#each idps as i}
          <option value={i.id}>{i.name} ({i.type_name})</option>
        {/each}
      </select>
    {/if}

    <label class="field-label">Application name (also used as subdomain if not a full hostname)</label>
    <input class="text-input" bind:value={accessAppName} placeholder="dozzle or dozzle.example.com" />

    <button class="action-btn" onclick={setupAccess} disabled={cfBusy}>
      Create Access App + Policy (Google auth)
    </button>
  </div>

  {#if cfStage}
    <div class="cf-stage">{cfStage}</div>
  {/if}

  <div class="section">
    <div class="section-title">Tunnel logs</div>
    <div class="log-box">
      {#if !status?.log_tail?.length}
        <div class="log-empty">No logs yet</div>
      {/if}
      {#each status?.log_tail ?? [] as line}
        <div class="log-line" class:log-error={logLineClass(line) === "log-error"} class:log-ok={logLineClass(line) === "log-ok"}>{line}</div>
      {/each}
    </div>
  </div>
</div>

<style>
  .tunnel-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow-y: auto;
    padding: 0 0 24px 0;
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 12px;
    border-bottom: 1px solid var(--border, #2a2a3a);
    flex-shrink: 0;
  }

  .panel-title {
    display: flex;
    align-items: center;
    gap: 6px;
    font-weight: 600;
    color: var(--text-primary);
    font-size: var(--fs-11, 11px);
  }

  .panel-title svg {
    color: var(--accent-orange, #f59e0b);
  }

  .icon-btn {
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    padding: 4px;
    border-radius: 4px;
  }
  .icon-btn:hover {
    color: var(--text-primary);
    background: var(--bg-hover);
  }

  .status-banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    margin: 10px 12px 0;
    background: var(--bg-hover, #1b1b27);
    border-radius: 6px;
    border: 1px solid var(--border, #2a2a3a);
    font-size: var(--fs-10, 10px);
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent-gray, #6b7280);
    flex-shrink: 0;
  }

  .running .status-dot {
    background: var(--accent-green, #22c55e);
    box-shadow: 0 0 6px var(--accent-green, #22c55e);
  }

  .status-text {
    color: var(--text-primary);
    font-weight: 600;
  }

  .config-path {
    color: var(--text-muted);
    font-family: monospace;
    font-size: var(--fs-9-5, 9.5px);
    margin-left: auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .section {
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .section-title {
    font-weight: 700;
    color: var(--text-secondary, #c8c8d4);
    font-size: var(--fs-10, 10px);
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 2px;
  }

  .field-label {
    display: block;
    color: var(--text-muted);
    font-size: var(--fs-10, 10px);
  }
  .field-label.small {
    margin-top: 4px;
  }
  .field-label.tiny {
    font-size: var(--fs-9-5, 9.5px);
  }

  .text-input,
  select.text-input {
    width: 100%;
    box-sizing: border-box;
    background: var(--bg-input, #14141d);
    border: 1px solid var(--border, #2a2a3a);
    color: var(--text-primary);
    border-radius: 4px;
    padding: 6px 8px;
    font-size: var(--fs-10, 10px);
    font-family: inherit;
  }
  .text-input:focus {
    outline: none;
    border-color: var(--accent-blue, #3b82f6);
  }

  .grid-2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }

  .btn-row {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    margin-top: 4px;
  }

  .action-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    background: var(--accent-blue, #3b82f6);
    color: #fff;
    border: none;
    border-radius: 4px;
    padding: 6px 12px;
    font-size: var(--fs-10, 10px);
    font-weight: 600;
    cursor: pointer;
  }
  .action-btn:hover {
    filter: brightness(1.1);
  }
  .action-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .action-btn.danger {
    background: var(--accent-red, #ef4444);
  }
  .action-btn.ghost {
    background: transparent;
    border: 1px solid var(--border, #2a2a3a);
    color: var(--text-primary);
  }

  .cf-stage {
    margin: 0 12px 10px;
    padding: 8px 10px;
    border: 1px solid var(--border, #2a2a3a);
    border-radius: 4px;
    background: var(--bg-hover, #1b1b27);
    color: var(--accent-blue, #3b82f6);
    font-size: var(--fs-10, 10px);
  }

  .log-box {
    background: var(--bg-input, #14141d);
    border: 1px solid var(--border, #2a2a3a);
    border-radius: 4px;
    padding: 6px 8px;
    max-height: 220px;
    overflow-y: auto;
    font-family: monospace;
    font-size: var(--fs-9-5, 9.5px);
  }

  .log-line {
    color: var(--text-muted);
    white-space: pre-wrap;
    word-break: break-word;
    line-height: 1.5;
  }
  .log-error {
    color: var(--accent-red, #ef4444);
  }
  .log-ok {
    color: var(--accent-green, #22c55e);
  }
  .log-empty {
    color: var(--text-muted);
    font-style: italic;
    padding: 4px 0;
  }
</style>
