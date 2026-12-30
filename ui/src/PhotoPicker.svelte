<script>
  import { shrink } from "./photos.js";

  let { photo = $bindable(null) } = $props();
  let preview = $state("");
  let error = $state("");
  let busy = $state(false);
  let camera = $state();
  let files = $state();
  const onPhone = /Android/.test(navigator.userAgent);

  $effect(() => {
    if (!photo) return void (preview = "");
    const url = URL.createObjectURL(new Blob([photo.data], { type: photo.mime }));
    preview = url;
    return () => URL.revokeObjectURL(url);
  });

  async function pick({ currentTarget }) {
    const [file] = currentTarget.files;
    if (!file) return;
    busy = true;
    error = "";
    try {
      photo = await shrink(file);
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
      currentTarget.value = ""; // so the same picture can be picked again
    }
  }
</script>

<div class="picker">
  {#if preview}
    <img class="photo" src={preview} alt="The one you picked" />
    <button type="button" class="quiet" onclick={() => (photo = null)}>Remove photo</button>
  {:else}
    <div class="choices">
      {#if onPhone}
        <button type="button" class="quiet" disabled={busy} onclick={() => camera.click()}>Take photo</button>
      {/if}
      <button type="button" class="quiet" disabled={busy} onclick={() => files.click()}>
        {busy ? "Preparing photo…" : "Choose photo"}
      </button>
    </div>
  {/if}
  <input bind:this={camera} class="from-camera" type="file" accept="image/*" capture="environment" onchange={pick} />
  <input bind:this={files} class="from-files" type="file" accept="image/*" onchange={pick} />
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</div>
