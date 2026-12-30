<script>
  // An object's history at a glance: one length of weave per turn, in its holder's colours.
  import { wear } from "./people.js";

  let { holders } = $props();
</script>

<div class="cord" aria-hidden="true">
  {#each holders as holder}<i class="weave" style={wear(holder)}></i>{/each}
</div>
