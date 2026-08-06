<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { activeTerminalSessionId, addToast } from "../stores.svelte";
  import { THEMES, FONTS, getStoredTheme, getStoredFont, getStoredFontSize, applyTheme, applyFont, applyFontSize } from "$lib/themes";

  type Tab = "appearance" | "engine" | "workspace" | "security" | "about";
  type RuntimeStatus = "unknown" | "checking" | "installed" | "missing";
  type Runtime = { id: string; name: string; description: string; command: string };

  let tab = $state<Tab>("engine");
  let currentTheme = $state(getStoredTheme());
  let currentFont = $state(getStoredFont());
  let currentFontSize = $state(getStoredFontSize());
  let terminalId = $state<string | null>(null);
  let saved = $state("");

  let passEnabled = $state(false);
  let passCurrent = $state("");
  let passNew = $state("");
  let passConfirm = $state("");
  let passBusy = $state(false);

  $effect(() => {
    invoke<{ enabled: boolean }>("app_password_status").then((r) => passEnabled = r.enabled).catch(() => passEnabled = false);
  });

  async function changePassword() {
    if (!passNew || passNew !== passConfirm) {
      addToast("Passwords do not match", "error");
      return;
    }
    if (passNew.length < 4) {
      addToast("Password must be at least 4 characters", "error");
      return;
    }
    passBusy = true;
    try {
      if (passEnabled && passCurrent) {
        const ok = await invoke<boolean>("app_password_verify", { password: passCurrent });
        if (!ok) {
          addToast("Current password is incorrect", "error");
          passBusy = false;
          return;
        }
      }
      await invoke("app_password_set", { password: passNew });
      passEnabled = true;
      passCurrent = "";
      passNew = "";
      passConfirm = "";
      addToast("App password saved", "success");
    } catch {
      addToast("Failed to save password", "error");
    }
    passBusy = false;
  }

  async function removePassword() {
    passBusy = true;
    try {
      if (passEnabled && passCurrent) {
        const ok = await invoke<boolean>("app_password_verify", { password: passCurrent });
        if (!ok) {
          addToast("Current password is incorrect", "error");
          passBusy = false;
          return;
        }
      }
      await invoke("app_password_remove");
      passEnabled = false;
      passCurrent = "";
      passNew = "";
      passConfirm = "";
      addToast("App password removed", "success");
    } catch {
      addToast("Failed to remove password", "error");
    }
    passBusy = false;
  }

  let gatewayUrl = $state(localStorage.getItem("nyxedit-9router-url") || "http://127.0.0.1:20128/v1");
  let gatewayKey = $state(localStorage.getItem("nyxedit-9router-key") || "");
  let gatewayModel = $state(localStorage.getItem("nyxedit-9router-model") || "auto");
  let instructions = $state(localStorage.getItem("nyxedit-global-instructions") || "");
  let allowRead = $state(localStorage.getItem("nyxedit-skill-read") !== "false");
  let allowWrite = $state(localStorage.getItem("nyxedit-skill-write") !== "false");
  let allowTerminal = $state(localStorage.getItem("nyxedit-skill-terminal") !== "false");

  const runtimes: Runtime[] = [
    { id: "opencode", name: "OpenCode Engine", description: "Agent engine for NyxEdit AI Chat over ACP.", command: "npm install -g opencode-ai; opencode --version\r\n" },
    { id: "9router", name: "9Router", description: "Model routing, fallback, account and quota management.", command: "npm install -g 9router; 9router\r\n" },
    { id: "headroom", name: "Headroom", description: "Optional context compressor connected behind 9Router.", command: "uv tool install --python 3.13 \"headroom-ai[all]\"; headroom proxy --port 8787\r\n" },
  ];
  let statuses = $state<Record<string, RuntimeStatus>>({ opencode: "unknown", "9router": "unknown", headroom: "unknown" });

  $effect(() => activeTerminalSessionId.subscribe((value) => terminalId = value));

  async function verify(runtime: Runtime) {
    statuses[runtime.id] = "checking";
    const found = runtime.id === "opencode"
      ? await invoke<string>("acp_engine_path").then(() => true).catch(() => false)
      : await invoke<boolean>("sys_check_installed", { cmd: runtime.id }).catch(() => false);
    statuses[runtime.id] = found ? "installed" : "missing";
  }

  async function installOrRun(runtime: Runtime) {
    if (!terminalId) {
      addToast("Open a terminal tab first so installation output stays visible", "error");
      return;
    }
    await invoke("pty_write", { sessionId: terminalId, data: runtime.command });
    addToast(`${runtime.name}: command sent to terminal`, "success");
  }

  function saveEngine() {
    localStorage.setItem("nyxedit-9router-url", gatewayUrl.trim());
    localStorage.setItem("nyxedit-9router-key", gatewayKey.trim());
    localStorage.setItem("nyxedit-9router-model", gatewayModel.trim());
    saved = "AI route saved";
    setTimeout(() => saved = "", 1800);
  }

  function saveWorkspace() {
    localStorage.setItem("nyxedit-global-instructions", instructions);
    localStorage.setItem("nyxedit-skill-read", String(allowRead));
    localStorage.setItem("nyxedit-skill-write", String(allowWrite));
    localStorage.setItem("nyxedit-skill-terminal", String(allowTerminal));
    saved = "Workspace policy saved";
    setTimeout(() => saved = "", 1800);
  }
</script>

<div class="settings-lite">
  <nav class="tabs" aria-label="Settings sections">
    <button class:active={tab === "appearance"} onclick={() => tab = "appearance"}>Appearance</button>
    <button class:active={tab === "engine"} onclick={() => tab = "engine"}>AI Engine</button>
    <button class:active={tab === "workspace"} onclick={() => tab = "workspace"}>Workspace</button>
    <button class:active={tab === "security"} onclick={() => tab = "security"}>Security</button>
    <button class:active={tab === "about"} onclick={() => tab = "about"}>About</button>
  </nav>

  <main class="content">
    {#if tab === "engine"}
      <header><h2>OpenCode Engine</h2><p>NyxEdit controls the UI; OpenCode handles the agent.</p></header>
      <section class="card route-card">
        <label>9Router API URL<input bind:value={gatewayUrl} placeholder="http://127.0.0.1:20128/v1" /></label>
        <label>API Key<input type="password" bind:value={gatewayKey} placeholder="9Router API key" /></label>
        <label>Model / Combo<input bind:value={gatewayModel} placeholder="auto, ultra, fast..." /></label>
        <button class="primary" onclick={saveEngine}>Save OpenCode Route</button>
      </section>
      <div class="flow">NyxEdit → OpenCode ACP → 9Router → Headroom → Provider</div>
      <div class="runtime-list">
        {#each runtimes as runtime}
          <section class="card runtime">
            <div><h3>{runtime.name}</h3><p>{runtime.description}</p></div>
            <span class:ok={statuses[runtime.id] === "installed"} class:bad={statuses[runtime.id] === "missing"}>
              {statuses[runtime.id] === "checking" ? "Checking…" : statuses[runtime.id] === "installed" ? "Installed" : statuses[runtime.id] === "missing" ? "Not detected" : "Not checked"}
            </span>
            <div class="actions"><button onclick={() => verify(runtime)}>Verify</button><button class="primary" onclick={() => installOrRun(runtime)}>Install / Run</button></div>
          </section>
        {/each}
      </div>
      <p class="note">Enable Headroom as the external compressor from the 9Router dashboard. Do not compress again inside NyxEdit.</p>
    {:else if tab === "workspace"}
      <header><h2>Workspace Policy</h2><p>Extra NyxEdit guardrails around OpenCode file and terminal access.</p></header>
      <section class="card workspace-card">
        <label>Workspace instructions<textarea bind:value={instructions} rows="7" placeholder="Project-specific coding rules…"></textarea></label>
        <div class="checks">
          <label><input type="checkbox" bind:checked={allowRead} /> Read files</label>
          <label><input type="checkbox" bind:checked={allowWrite} /> Write files</label>
          <label><input type="checkbox" bind:checked={allowTerminal} /> Use terminal</label>
        </div>
        <button class="primary" onclick={saveWorkspace}>Save Workspace Policy</button>
      </section>
    {:else if tab === "appearance"}
      <header><h2>Appearance</h2><p>Editor theme and typography.</p></header>
      <section class="card">
        <label>Theme<select bind:value={currentTheme} onchange={() => applyTheme(currentTheme)}>{#each Object.entries(THEMES) as [id, theme]}<option value={id}>{theme.name}</option>{/each}</select></label>
        <label>Font<select bind:value={currentFont} onchange={() => applyFont(currentFont)}>{#each FONTS as font}<option value={font.value}>{font.label}</option>{/each}</select></label>
        <label>Font size <span>{currentFontSize}px</span><input type="range" min="9" max="24" bind:value={currentFontSize} oninput={() => applyFontSize(currentFontSize)} /></label>
        <pre style:font-family={currentFont} style:font-size={`${currentFontSize}px`}>const nyx = "lightweight";</pre>
      </section>
    {:else if tab === "security"}
      <header><h2>Security</h2><p>Protect this NyxEdit instance with an app password shown on startup.</p></header>
      <section class="card pass-card">
        <div class="pass-status">
          <span class={passEnabled ? "ok" : "bad"}>{passEnabled ? "Enabled" : "Disabled"}</span>
        </div>
        {#if passEnabled}<label>Current password<input type="password" bind:value={passCurrent} placeholder="Current password" /></label>{/if}
        <label>New password<input type="password" bind:value={passNew} placeholder="At least 4 characters" /></label>
        <label>Confirm new password<input type="password" bind:value={passConfirm} placeholder="Repeat new password" /></label>
        <div class="actions">
          <button class="primary" onclick={changePassword} disabled={passBusy}>{passEnabled ? "Change Password" : "Set Password"}</button>
          {#if passEnabled}<button onclick={removePassword} disabled={passBusy}>Remove Password</button>{/if}
        </div>
      </section>
    {:else}
      <header><h2>NyxEdit</h2><p>AI-native IoT workshop built with Tauri, Rust and Svelte.</p></header>
      <section class="card about"><h3>Runtime architecture</h3><p>OpenCode owns agents and tools. 9Router owns model routing and quota. Headroom owns compression. NyxEdit stays focused on editing, terminal, workspace and embedded development.</p><p>Created by saifll aka renagge39.</p></section>
    {/if}
    {#if saved}<div class="saved">{saved}</div>{/if}
  </main>
</div>

<style>
  .settings-lite{height:100%;display:flex;flex-direction:column;background:var(--bg-primary);color:var(--text-primary);overflow:hidden}.tabs{height:44px;display:flex;gap:4px;align-items:end;padding:0 14px;border-bottom:1px solid var(--border-primary);background:var(--bg-secondary);flex-shrink:0}.tabs button{height:36px;padding:0 14px;border:0;border-bottom:2px solid transparent;background:transparent;color:var(--text-muted);cursor:pointer;font-size:var(--fs-11);font-weight:600}.tabs button:hover{color:var(--text-primary)}.tabs button.active{color:var(--accent-blue);border-bottom-color:var(--accent-blue)}.content{width:min(880px,calc(100% - 32px));margin:0 auto;padding:24px 0 48px;overflow-y:auto}header{margin-bottom:18px}h2,h3,p{margin:0}h2{font-size:var(--fs-18);margin-bottom:5px}h3{font-size:var(--fs-12)}header p,.card p,.note{color:var(--text-muted);font-size:var(--fs-11);line-height:1.55}.card{padding:16px;background:var(--bg-secondary);border:1px solid var(--border-primary);border-radius:10px}.pass-status{display:flex;align-items:center;margin-bottom:10px}.pass-status span{padding:4px 10px;border-radius:6px;font-size:var(--fs-10);font-weight:600}.pass-status .ok{color:var(--accent-green);background:color-mix(in srgb,var(--accent-green) 12%,transparent)}.pass-status .bad{color:var(--accent-yellow);background:color-mix(in srgb,var(--accent-yellow) 12%,transparent)}.pass-card .actions{margin-top:10px;display:flex;gap:8px}.route-card{display:grid;grid-template-columns:2fr 1fr 1fr auto;gap:10px;align-items:end}.card label{display:flex;flex-direction:column;gap:6px;color:var(--text-secondary);font-size:var(--fs-10);font-weight:600}input,textarea,select{box-sizing:border-box;width:100%;padding:8px 10px;border:1px solid var(--border-subtle);border-radius:6px;background:var(--bg-surface);color:var(--text-primary);font:inherit;outline:none}input:focus,textarea:focus,select:focus{border-color:var(--accent-blue)}button{font:inherit}.primary,.actions button{padding:8px 12px;border:1px solid var(--border-primary);border-radius:6px;background:var(--bg-surface);color:var(--text-secondary);cursor:pointer;white-space:nowrap}.primary{border-color:var(--accent-blue);background:var(--accent-blue);color:#fff}.flow{margin:12px 0;padding:10px 14px;border-radius:7px;background:color-mix(in srgb,var(--accent-blue) 8%,transparent);color:var(--accent-blue);font-family:monospace;font-size:var(--fs-11);text-align:center}.runtime-list{display:grid;gap:9px}.runtime{display:grid;grid-template-columns:1fr auto auto;gap:16px;align-items:center}.runtime h3{margin-bottom:4px}.runtime>span{font-size:var(--fs-10);color:var(--text-muted)}.runtime>span.ok{color:var(--accent-green)}.runtime>span.bad{color:var(--accent-red)}.actions{display:flex;gap:6px}.note{margin:12px 2px}.workspace-card{display:grid;gap:14px}.checks{display:flex;gap:20px;flex-wrap:wrap}.checks label{flex-direction:row;align-items:center}.checks input{width:auto}pre{padding:16px;border-radius:7px;background:var(--bg-primary);color:var(--accent-green);overflow:auto}.about{display:grid;gap:10px}.saved{position:fixed;right:20px;bottom:34px;padding:9px 14px;border-radius:7px;background:var(--accent-green);color:#08130d;font-size:var(--fs-11);font-weight:700}@media(max-width:760px){.route-card{grid-template-columns:1fr}.runtime{grid-template-columns:1fr}.actions{justify-content:flex-start}.tabs{overflow-x:auto}.tabs button{padding:0 9px}}
</style>
