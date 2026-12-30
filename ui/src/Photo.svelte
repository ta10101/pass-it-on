<script>
  import { getContext } from "svelte";
  import { key, photoUrl } from "./holochain.js";

  let { hash, alt, thumb = false } = $props();
  const group = getContext("group");
  let url = $state("");
  let id = $derived(key(hash));

  // A photo can arrive after the words about it, so keep asking until it's here.
  $effect(() => {
    id;
    let timer;
    let stopped = false;
    const look = async () => {
      const found = await photoUrl(group(), hash).catch(() => null);
      if (stopped) return;
      if (found) url = found;
      else timer = setTimeout(look, 4000);
    };
    look();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  });
</script>

{#if url}
  <img class={thumb ? "thumb" : "photo"} src={url} {alt} />
{:else if !thumb}
  <p class="quiet" role="status">The photo hasn't reached this device yet.</p>
{/if}
