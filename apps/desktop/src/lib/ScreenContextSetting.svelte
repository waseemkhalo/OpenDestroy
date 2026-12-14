<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { ScanText } from "@lucide/svelte";

  // Native-only: the browser preview cannot read other apps.
  const native = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  let enabled = $state(true);
  let busy = $state(false);
  let error = $state("");

  onMount(() => {
    if (!native) return;
    void invoke<boolean>("screen_context_enabled").then(value => (enabled = value)).catch(() => {});
  });

  async function toggle() {
    if (!native || busy) return;
    busy = true;
    error = "";
    try {
      enabled = await invoke<boolean>("set_screen_context_enabled", { enabled: !enabled });
    } catch {
      error = "Could not save this setting.";
    } finally {
      busy = false;
    }
  }
</script>

<button type="button" class="screen-context" class:selected={enabled} role="switch" aria-checked={enabled} disabled={!native || busy} onclick={toggle}>
  <span class="icon" aria-hidden="true"><ScanText size={16} strokeWidth={1.7} /></span>
  <span class="copy">
    <strong>Spell names from your screen</strong>
    <small>When you dictate, Destroy reads the window you're typing in, on this Mac only, and fixes names to match how they're written there. Nothing is saved or sent. Password fields are never read.</small>
    {#if !native}<small>Available in the Mac app.</small>{/if}
    {#if error}<small class="error" role="alert">{error}</small>{/if}
  </span>
  <span class="state">{enabled ? "On" : "Off"}</span>
</button>

<style>
  .screen-context{display:grid;grid-template-columns:28px 1fr auto;gap:12px;align-items:start;width:100%;margin:0 0 22px;padding:14px;border:1px solid var(--line,#ffffff1f);border-radius:16px;background:#151515;color:var(--ivory,#f1eee7);text-align:left;cursor:pointer;transition:border-color 170ms ease,background 170ms ease}
  .screen-context:hover:not(:disabled){border-color:#ffffff30}
  .screen-context.selected{border-color:#ffffff3d;background:#1c1c1c}
  .screen-context:disabled{cursor:default;opacity:.7}
  .screen-context:focus-visible{outline:2px solid var(--ivory,#f1eee7);outline-offset:3px}
  .icon{display:grid;place-items:center;width:28px;height:28px;border-radius:9px;background:#ffffff0d;color:#c7c3b9}
  strong{display:block;font-size:12px;font-weight:600}
  small{display:block;margin-top:5px;color:var(--muted,#aaa9a2);font-size:10px;line-height:1.45}
  .error{color:#edb3ad}
  .state{padding:3px 8px;border-radius:999px;background:#ffffff0d;color:#c7c3b9;font-size:10px}
  .selected .state{background:var(--ivory,#f1eee7);color:#111}
</style>
