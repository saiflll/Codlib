<script lang="ts">
  import { onMount } from "svelte";
  import { LogicalPosition, LogicalSize } from "@tauri-apps/api/dpi";
  import { Webview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  interface Props { id: string; active: boolean; initialUrl?: string; }
  let { id, active, initialUrl = "https://www.google.com" }: Props = $props();
  let host: HTMLDivElement;
  let webview: Webview | null = null;
  let address = $state(initialUrl);
  let loading = $state(false);
  let floating = $state(false);
  let error = $state("");
  const label = `browser-${id.replace(/[^a-zA-Z0-9-]/g, "-")}`;

  function normalize(input: string): string {
    const value = input.trim();
    if (!value) return "https://www.google.com";
    if (/^https?:\/\//i.test(value)) return value;
    if (value.includes(".") && !value.includes(" ")) return `https://${value}`;
    return `https://www.google.com/search?q=${encodeURIComponent(value)}`;
  }

  async function syncBounds() {
    if (!webview || !active || !host) return;
    const rect = host.getBoundingClientRect();
    if (rect.width < 2 || rect.height < 2) return;
    await webview.setPosition(new LogicalPosition(rect.left, rect.top));
    await webview.setSize(new LogicalSize(rect.width, rect.height));
  }

  async function createBrowser(url: string) {
    loading = true;
    error = "";
    if (webview) await webview.close().catch(() => {});
    address = normalize(url);
    const rect = host.getBoundingClientRect();
    webview = new Webview(getCurrentWindow(), label, {
      url: address,
      x: rect.left,
      y: rect.top,
      width: Math.max(rect.width, 100),
      height: Math.max(rect.height, 100),
    });
    webview.once("tauri://created", async () => { loading = false; await syncBounds(); if (!active) await webview?.hide(); });
    webview.once("tauri://error", (event) => { loading = false; error = String(event.payload); });
  }

  $effect(() => {
    if (!webview) return;
    if (active) { webview.show().then(syncBounds); } else { webview.hide(); }
  });
  $effect(() => { floating; requestAnimationFrame(syncBounds); });

  onMount(() => {
    createBrowser(address);
    const observer = new ResizeObserver(() => requestAnimationFrame(syncBounds));
    observer.observe(host);
    window.addEventListener("resize", syncBounds);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", syncBounds);
      webview?.close().catch(() => {});
      webview = null;
    };
  });
</script>

<div class="browser-shell" class:floating>
  <div class="browser-toolbar">
    <button onclick={() => createBrowser(address)} title="Reload">↻</button>
    <input bind:value={address} onkeydown={(event) => event.key === "Enter" && createBrowser(address)} aria-label="Address or Google search" />
    <button onclick={() => floating = !floating} title={floating ? "Dock browser" : "Float inside NyxEdit"}>{floating ? "▣" : "◫"}</button>
  </div>
  <div class="browser-host" bind:this={host}>
    {#if loading}<div class="browser-status">Loading…</div>{/if}
    {#if error}<div class="browser-status error">{error}</div>{/if}
  </div>
</div>

<style>
  .browser-shell{display:flex;flex-direction:column;width:100%;height:100%;background:var(--bg-primary);overflow:hidden}.browser-shell.floating{position:fixed;z-index:2500;right:24px;bottom:42px;width:min(900px,75vw);height:min(680px,78vh);border:1px solid var(--border-primary);border-radius:12px;box-shadow:0 18px 60px rgba(0,0,0,.55)}.browser-toolbar{height:38px;display:flex;align-items:center;gap:6px;padding:0 8px;background:var(--bg-secondary);border-bottom:1px solid var(--border-primary);flex-shrink:0}.browser-toolbar button{width:28px;height:28px;border:1px solid var(--border-subtle);border-radius:5px;background:var(--bg-surface);color:var(--text-secondary);cursor:pointer}.browser-toolbar input{flex:1;padding:6px 10px;border:1px solid var(--border-subtle);border-radius:6px;background:var(--bg-primary);color:var(--text-primary);font-size:var(--fs-11);outline:none}.browser-toolbar input:focus{border-color:var(--accent-blue)}.browser-host{position:relative;flex:1;min-height:100px;background:#fff}.browser-status{position:absolute;z-index:1;inset:0;display:grid;place-items:center;background:var(--bg-primary);color:var(--text-muted);font-size:var(--fs-11)}.browser-status.error{color:var(--accent-red)}
</style>
