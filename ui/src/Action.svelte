<script>
  // A form that runs one action, shows its error, and can't be sent twice.
  let { run, label, working = "Working…", ready = true, quiet = false, children } = $props();
  let busy = $state(false);
  let error = $state("");

  async function submit(event) {
    event.preventDefault();
    if (busy || !ready) return;
    busy = true;
    error = "";
    try {
      await run();
    } catch (e) {
      error = String(e?.message ?? e);
    } finally {
      busy = false;
    }
  }
</script>

<form onsubmit={submit}>
  {@render children?.()}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <button class={{ quiet }} disabled={busy || !ready}>{busy ? working : label}</button>
</form>
