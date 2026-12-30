<script>
  import Action from "./Action.svelte";
  import Stretch from "./Stretch.svelte";
  import { lookFor, wear } from "./people.js";
  import { MAX_GROUP_NAME, joinGroup, startGroup } from "./holochain.js";

  let { groups, reload } = $props();
  // The title passes from one set of colours to the next, like everything else in the app.
  const OPENING = [
    { colour: "#ff5533", ink: "#000", weave: 0 },
    { colour: "#ffc400", ink: "#000", weave: 2 },
    { colour: "#2438ff", ink: "#fff", weave: 1 },
  ];
  let name = $state("");
  let invite = $state("");

  async function enter(opening) {
    const id = await opening;
    await reload();
    location.hash = `#/${id}`;
  }
</script>

<main>
  {#if groups.length}
    <h1><Stretch text="Pass it on" size={52} most={1} /></h1>
    <ul class="strips">
      {#each groups as group (group.id)}
        <li>
          <a class="strip" style={wear(lookFor(group.seed))} href={`#/${group.id}`}>
            <div class="about"><strong><Stretch text={group.name} size={40} most={2} /></strong></div>
            <i class="weave"></i>
          </a>
        </li>
      {/each}
    </ul>
  {:else}
    <h1 class="title" aria-label="Pass it on">
      {#each ["Pass", "it", "on"] as word, i}
        <span style={wear(OPENING[i])}>{word}<i class="weave"></i></span>
      {/each}
    </h1>
    <p class="lead">
      Send something around a group of friends. Everyone who has it adds a bit to its story, then
      hands it to the next person.
    </p>
  {/if}

  <a class="button quiet" href="#/scan">Scan an invite or tag</a>

  <section>
    <h2>Start a group</h2>
    <Action run={() => enter(startGroup(name))} label="Start group" working="Starting…" ready={!!name.trim()}>
      <label for="group-name">Group name</label>
      <input id="group-name" bind:value={name} maxlength={MAX_GROUP_NAME} autocomplete="off" />
    </Action>
  </section>

  <section>
    <h2>Join a group</h2>
    <Action run={() => enter(joinGroup(invite))} label="Join group" working="Joining…" ready={!!invite.trim()}>
      <label for="invite">Invite from someone in the group</label>
      <textarea id="invite" bind:value={invite} rows="3" autocomplete="off" autocapitalize="off" spellcheck="false"></textarea>
    </Action>
  </section>
</main>
