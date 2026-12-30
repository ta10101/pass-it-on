<script>
  import { shortCode, tagFor } from "./holochain.js";
  import Qr from "./Qr.svelte";
  import Stretch from "./Stretch.svelte";

  let { journey } = $props();

  function print() {
    if (window.AndroidPrinter) window.AndroidPrinter.print(`Tag for ${journey.name}`);
    else window.print();
  }
</script>

<h1><Stretch text={`Tag for ${journey.name}`} size={48} /></h1>
<p>Print this and attach it. Members scan it to open the story. Anyone else sees only what's printed here.</p>
<div class="tag">
  <Qr text={tagFor(journey.object)} label="Tag QR code" />
  <strong>{journey.name}</strong>
  <p class="code">{shortCode(journey.object)}</p>
  <p>I'm being passed around a group. Scan me in the Pass it on app.</p>
</div>
<button class="after-tag" onclick={print}>Print tag</button>
<p class="quiet">No printer? Write the code on the object instead.</p>
