<script>
  import { statusBar } from "./device.js";
  import { connect, listGroups } from "./holochain.js";
  import Group from "./Group.svelte";
  import Groups from "./Groups.svelte";
  import Scan from "./Scan.svelte";

  statusBar("#000");

  let groups = $state(null);
  let error = $state("");
  // Addresses look like #/group.0/uhCkk…, so the phone's back button works.
  let route = $state([]);

  const readRoute = () => (route = location.hash.slice(2).split("/").filter(Boolean));
  readRoute();

  async function reload() {
    groups = await listGroups();
  }

  connect()
    .then(reload)
    .catch((e) => (error = String(e?.message ?? e)));

  let group = $derived(groups?.find(({ id }) => id === route[0]));
</script>

<svelte:window onhashchange={() => (readRoute(), scrollTo(0, 0))} />

{#if error}
  <main>
    <h1>Pass it on couldn't start</h1>
    <p>Close the app and open it again.</p>
    <p class="quiet">{error}</p>
  </main>
{:else if !groups}
  <main><p class="quiet" role="status">Starting…</p></main>
{:else if route[0] === "scan"}
  <Scan {reload} />
{:else if group}
  {#key group.id}<Group {group} object={route[1]} page={route[2]} />{/key}
{:else}
  <Groups {groups} {reload} />
{/if}
