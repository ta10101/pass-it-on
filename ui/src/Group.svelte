<script>
  import { onMount, setContext } from "svelte";
  import Action from "./Action.svelte";
  import Cord from "./Cord.svelte";
  import Journey from "./Journey.svelte";
  import Photo from "./Photo.svelte";
  import PhotoPicker from "./PhotoPicker.svelte";
  import Qr from "./Qr.svelte";
  import Stretch from "./Stretch.svelte";
  import Tag from "./Tag.svelte";
  import { call, inviteFor, key, me } from "./holochain.js";
  import { howLong, list, people, wear } from "./people.js";

  let { group, object, page } = $props();
  // Photos deep in the page need to know which group to ask.
  setContext("group", () => group.id);
  let members = $state.raw(null);
  let journeys = $state.raw([]);
  let error = $state("");
  let nickname = $state("");
  let objectName = $state("");
  let objectPhoto = $state.raw(null);
  let copied = $state(false);

  let who = $derived(people(members ?? []));
  let joined = $derived(members?.some((member) => key(member.key) === me));
  let open = $derived(object && journeys.find((journey) => key(journey.object) === object));
  let sorted = $derived([...journeys].sort((a, b) => latest(b) - latest(a)));

  const latest = (journey) => Number(journey.turns.at(-1).started_at);
  const holders = (journey) =>
    journey.turns.filter((turn) => journey.current.some((hash) => key(hash) === key(turn.hash)));
  const offeredToMe = (journey) =>
    holders(journey).find((turn) => turn.offers.some((o) => !o.accepted && key(o.to) === me));

  async function refresh() {
    [members, journeys] = await Promise.all([
      call(group.id, "list_members"),
      call(group.id, "list_objects"),
    ]);
  }

  // Look for news from the others every few seconds, but never while the app is in the background.
  onMount(() => {
    let timer;
    let stopped = false;
    const look = async () => {
      if (!document.hidden) {
        try {
          await refresh();
          error = "";
        } catch (e) {
          error = e.message;
        }
      }
      if (!stopped) timer = setTimeout(look, 4000);
    };
    look();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  });

  /** Do something, then show its result straight away. */
  async function act(name, payload) {
    const result = await call(group.id, name, payload);
    await refresh();
    return result;
  }

  async function copyInvite(event) {
    const box = event.currentTarget.parentElement.querySelector("textarea");
    try {
      await navigator.clipboard.writeText(box.value);
      copied = true;
    } catch {
      box.focus();
      box.select();
      copied = document.execCommand("copy");
    }
  }

  async function addObject() {
    const hash = await act("create_object", { name: objectName.trim(), photo: objectPhoto });
    objectName = "";
    objectPhoto = null;
    location.hash = `#/${group.id}/${key(hash)}`;
  }
</script>

{#if !members}
  <main>
    <a class="back" href="#/">All groups</a>
    <h1>{group.name}</h1>
    {#if error}<p class="error" role="alert">{error}</p>
    {:else}<p class="quiet" role="status">Opening the group…</p>{/if}
  </main>
{:else if !joined}
  <main>
    <a class="back" href="#/">All groups</a>
    <h1>{group.name}</h1>
    <Action run={() => act("set_nickname", nickname.trim())} label="Join in" ready={!!nickname.trim()}>
      <label for="nickname">Your nickname in this group</label>
      <input id="nickname" bind:value={nickname} maxlength="40" autocomplete="off" />
      <p>
        Everyone in the group keeps a copy of what you add. It can't be edited or deleted
        afterwards, so only share what you're happy for them to keep.
      </p>
    </Action>
  </main>
{:else if object}
  <main class={{ story: open && page !== "tag" }}>
    {#if page === "tag"}<a class="back" href={`#/${group.id}/${object}`}>{open?.name ?? group.name}</a>
    {:else if !open}<a class="back" href={`#/${group.id}`}>{group.name}</a>{/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if open && page === "tag"}
      <Tag journey={open} />
    {:else if open}
      {#key object}<Journey journey={open} {who} {act} {group} />{/key}
    {:else}
      <p class="quiet" role="status">This object hasn't reached this device yet.</p>
    {/if}
  </main>
{:else}
  <main>
    <a class="back" href="#/">All groups</a>
    <h1><Stretch text={group.name} size={52} /></h1>
    {#if error}<p class="error" role="alert">{error}</p>{/if}

    {#if journeys.length}
      <ul class="strips">
        {#each sorted as journey (key(journey.object))}
          {@const offer = offeredToMe(journey)}
          <li>
            <a class="strip" style={journey.split ? "" : wear(who.get(holders(journey)[0].holder))} href={`#/${group.id}/${key(journey.object)}`}>
              <div class="about">
                <strong><Stretch text={journey.name} size={40} most={2} /></strong>
                {#if offer}
                  <span class="call">{who.get(offer.holder).name} is handing this to you</span>
                {:else if journey.split}
                  <span>Split between {list(holders(journey).map((turn) => who.call(turn.holder)))}</span>
                {:else}
                  {@const [turn] = holders(journey)}
                  <span>
                    {who.call(turn.holder)}
                    {key(turn.holder) === me ? "have" : "has"} had it for {howLong(turn.started_at)}
                  </span>
                {/if}
              </div>
              {#if journey.photo}<Photo hash={journey.photo} alt="" thumb />{/if}
              <Cord holders={journey.turns.map((turn) => who.get(turn.holder))} />
            </a>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="lead">Nothing is going around yet. Pick an object and add it.</p>
    {/if}

    <a class="button quiet" href="#/scan">Scan a tag</a>

    <section>
      <h2>Add an object</h2>
      <Action run={addObject} label="Add object" working="Adding…" ready={!!objectName.trim()}>
        <label for="object-name">What is it?</label>
        <input id="object-name" bind:value={objectName} maxlength="80" autocomplete="off" />
        <PhotoPicker bind:photo={objectPhoto} />
      </Action>
    </section>

    <section>
      <h2>Members</h2>
      <ul class="people">
        {#each who.all as person (person.id)}
          <li style={wear(person)}>{person.name}{person.id === me ? " (you)" : ""}</li>
        {/each}
      </ul>
    </section>

    <section>
      <h2>Invite someone</h2>
      <p>Let them scan this, or send them the text below it. Anyone who has either can join and see everything, and it can't be cancelled.</p>
      <Qr text={inviteFor(group)} label="Invite QR code" />
      <textarea id="invite-out" aria-label="Invite" readonly rows="3" onfocus={(e) => e.currentTarget.select()}>{inviteFor(group)}</textarea>
      <button class="quiet" onclick={copyInvite}>{copied ? "Copied" : "Copy invite"}</button>
    </section>
  </main>
{/if}
