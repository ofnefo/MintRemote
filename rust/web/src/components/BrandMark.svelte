<script lang="ts">
  // The MintRemote mark: a routed "M" with a remote endpoint dot. The product
  // name next to it supplies the accessible name.
  let { size = 32 }: { size?: number } = $props();
</script>

<svg class="brand-mark" width={size} height={size} viewBox="0 0 32 32" aria-hidden="true" focusable="false">
  <rect x="1" y="1" width="30" height="30" rx="8" fill="var(--brand)" />
  <path d="M8 22V10.5L16 17l8-6.5V22" fill="none" stroke="var(--brand-ink)"
    stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" />
  <circle cx="23.5" cy="8.5" r="1.7" fill="var(--brand-ink)" />
</svg>

<style>
  .brand-mark { flex: none; display: block; }
</style>
