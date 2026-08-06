<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type Props = {
    onUnlock: () => void;
    onChangePassword?: () => void;
  };
  let { onUnlock, onChangePassword = () => {} } = $props();

  let password = $state("");
  let error = $state("");
  let busy = $state(false);

  async function unlock() {
    if (!password) {
      error = "Enter your password";
      return;
    }
    busy = true;
    error = "";
    try {
      const ok = await invoke<boolean>("app_password_verify", { password });
      if (ok) {
        password = "";
        onUnlock();
      } else {
        error = "Incorrect password";
      }
    } catch (e: any) {
      error = typeof e === "string" ? e : e.message || "Unlock failed";
    } finally {
      busy = false;
    }
  }
</script>

<div class="lock-overlay">
  <div class="lock-card">
    <div class="lock-logo">
      <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z"/><polyline points="14 2 14 8 20 8"/></svg>
    </div>
    <h1>NyxEdit</h1>
    <p class="subtitle">Enter your password to unlock the workspace</p>
    <form onsubmit={(e) => { e.preventDefault(); unlock(); }}>
      <input
        type="password"
        bind:value={password}
        placeholder="Password"
        autofocus
        aria-label="Password"
        onkeydown={(e) => { if (e.key === "Enter") unlock(); }}
      />
      {#if error}
        <p class="error">{error}</p>
      {/if}
      <button type="submit" disabled={busy}>{busy ? "Unlocking..." : "Unlock"}</button>
    </form>
    <button class="forgot" onclick={() => onChangePassword()}>Change password</button>
  </div>
</div>

<style>
  .lock-overlay {
    position: fixed;
    inset: 0;
    z-index: 9999;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg-primary, #0f0f15);
    backdrop-filter: blur(20px);
  }

  .lock-card {
    width: 320px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 32px;
    background: var(--bg-secondary, #17171f);
    border: 1px solid var(--border-primary, #2a2a3a);
    border-radius: 14px;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.45);
  }

  .lock-logo {
    color: var(--accent-blue, #3b82f6);
    display: flex;
  }

  h1 {
    margin: 0;
    font-size: 20px;
    color: var(--text-primary, #e8e8f0);
  }

  .subtitle {
    margin: 0 0 8px;
    font-size: var(--fs-11, 11px);
    color: var(--text-muted, #9a9ab0);
    text-align: center;
  }

  form {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  input {
    width: 100%;
    box-sizing: border-box;
    padding: 10px 12px;
    border: 1px solid var(--border-subtle, #2a2a3a);
    border-radius: 8px;
    background: var(--bg-surface, #1c1c26);
    color: var(--text-primary, #e8e8f0);
    font-size: var(--fs-12, 12px);
    outline: none;
  }
  input:focus {
    border-color: var(--accent-blue, #3b82f6);
  }

  button {
    padding: 10px 12px;
    border: none;
    border-radius: 8px;
    background: var(--accent-blue, #3b82f6);
    color: #fff;
    font-size: var(--fs-12, 12px);
    font-weight: 600;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .error {
    margin: 0;
    color: var(--accent-red, #ef4444);
    font-size: var(--fs-10, 10px);
    text-align: center;
  }

  .forgot {
    background: none;
    color: var(--text-muted, #9a9ab0);
    font-size: var(--fs-10, 10px);
    padding: 4px;
  }
  .forgot:hover {
    color: var(--accent-blue, #3b82f6);
  }
</style>
