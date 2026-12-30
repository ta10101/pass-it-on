<script>
  import Action from "./Action.svelte";
  import { key, me } from "./holochain.js";
  import { onDestroy } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { statusBar } from "./device.js";
  import { date, howLong, list, wear } from "./people.js";
  import Photo from "./Photo.svelte";
  import PhotoPicker from "./PhotoPicker.svelte";
  import Stretch from "./Stretch.svelte";

  let { journey, who, act, group } = $props();
  let panel = $state("");
  let text = $state("");
  let place = $state("");
  let photo = $state.raw(null);
  let receiver = $state("");

  const same = (a, b) => key(a) === key(b);
  let current = $derived(journey.turns.filter((t) => journey.current.some((h) => same(h, t.hash))));
  let mine = $derived(current.filter((turn) => key(turn.holder) === me).at(-1));
  let toMe = $derived(
    current.flatMap((turn) =>
      turn.offers
        .filter((offer) => !offer.accepted && key(offer.to) === me)
        .slice(-1)
        .map((offer) => ({ ...offer, from: turn.holder })),
    ),
  );
  let offered = $derived([...new Set((mine?.offers ?? []).map((o) => who.get(o.to).name))]);
  let others = $derived(who.all.filter((person) => person.id !== me));
  let canTakeBack = $derived(
    key(journey.creator) === me && current.some((turn) => key(turn.holder) !== me),
  );

  // Taking back both halves of a split writes two take-backs. Show the one that carries on.
  let shown = $derived(
    journey.turns.filter(
      (turn) =>
        turn.start !== "TakenBack" ||
        turn.chapters.length ||
        current.includes(turn) ||
        journey.turns.some((next) => next.previous && same(next.previous, turn.hash)),
    ),
  );

  // Whoever has the object owns the screen. A split belongs to nobody, so it stays white.
  let holder = $derived(who.get(current.at(-1).holder));
  $effect(() => statusBar(journey.split ? "#000" : holder.ink));
  onDestroy(() => statusBar("#000"));

  // At a handover the new holder's colour is pulled across, over the old one.
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const duration = still ? 0 : 750;
  const pull = () => ({ duration, easing: cubicInOut, css: (t) => `transform: translateX(${(1 - t) * 105}%)` });
  const stay = () => ({ duration, css: () => "" });

  function begin(turn) {
    if (turn.start === "Created") return "Started its journey";
    if (turn.start === "TakenBack") return "Took it back";
    const from = journey.turns.find((t) => same(t.hash, turn.previous));
    return from ? `Got it from ${who.get(from.holder).name}` : "Accepted it";
  }

  const toggle = (name) => (panel = panel === name ? "" : name);

  async function addChapter() {
    await act("add_chapter", {
      object: journey.object,
      text: text.trim(),
      photo,
      place: place.trim() || null,
    });
    text = place = panel = "";
    photo = null;
  }

  async function handOver() {
    const to = others.find((person) => person.id === receiver);
    await act("offer", { object: journey.object, to: to.hash });
    panel = receiver = "";
    scrollTo({ top: 0 });
  }

  async function takeBack() {
    await act("take_back", journey.object);
    panel = "";
  }
</script>

<header class={["hero", { split: journey.split }]} style={journey.split ? "" : wear(holder)}>
  {#if !journey.split}
    {#key holder.id}
      <div class="flood" style={wear(holder)} in:pull out:stay></div>
    {/key}
  {/if}
  <a class="back" href={`#/${group.id}`}>{group.name}</a>
  <h1><Stretch text={journey.name} size={76} /></h1>

  {#if journey.split}
    <p class="lead">
      This story split: {list(current.map((turn) => who.call(turn.holder)))} each accepted it.
      {key(journey.creator) === me
        ? "Take it back to bring the story together."
        : `${who.get(journey.creator).name} can take it back to bring the story together.`}
    </p>
  {:else}
    <p class="lead">
      {who.call(current[0].holder)}
      {key(current[0].holder) === me ? "have" : "has"} had it for {howLong(current[0].started_at)}
    </p>
  {/if}
  {#if journey.incomplete}
    <p class="quiet" role="status">Part of this story hasn't reached this device yet.</p>
  {/if}

  {#each toMe as offer (key(offer.hash))}
    <section class="offer">
      <p><strong>{who.get(offer.from).name} is handing this to you.</strong> Accept once it's in your hands.</p>
      <Action run={() => act("accept", offer.hash)} label="I have it" working="Accepting…" />
    </section>
  {/each}

  {#if mine}
    <div class="choices">
      <button class={{ quiet: panel === "hand" }} aria-expanded={panel === "chapter"} onclick={() => toggle("chapter")}>Add chapter</button>
      <button class={{ quiet: panel !== "hand" }} aria-expanded={panel === "hand"} onclick={() => toggle("hand")}>Hand over</button>
    </div>
    {#if offered.length}
      <p>Waiting for {list(offered)} to accept.</p>
    {/if}
  {/if}
  {#if journey.photo}<Photo hash={journey.photo} alt={journey.name} />{/if}
</header>

{#if panel === "chapter" && mine}
  <section>
    <Action run={addChapter} label="Save chapter" working="Saving…" ready={!!text.trim() || !!photo}>
      <label for="chapter-text">What happened while you had it?</label>
      <textarea id="chapter-text" bind:value={text} rows="5" maxlength="2000"></textarea>
      <PhotoPicker bind:photo />
      <label for="chapter-place">Rough place (optional)</label>
      <input id="chapter-place" bind:value={place} maxlength="80" autocomplete="off" />
      <p class="quiet">Chapters can't be edited or deleted.</p>
    </Action>
  </section>
{:else if panel === "hand" && mine}
  <section>
    {#if others.length}
      <Action run={handOver} label="Hand over" working="Handing over…" ready={!!receiver}>
        <fieldset>
          <legend>Who gets it next?</legend>
          {#each others as person (person.id)}
            <label class="pick" style={wear(person)}>
              <input type="radio" name="receiver" value={person.id} bind:group={receiver} />
              {person.name}
            </label>
          {/each}
        </fieldset>
        <p>
          {offered.length
            ? "You've already offered it to someone. If both accept, the story splits."
            : "It stays yours until they accept."}
        </p>
      </Action>
    {:else}
      <p>Nobody else has joined yet. Invite someone from the group's page first.</p>
    {/if}
  </section>
{/if}

<ol class="journey">
  {#each shown as turn (key(turn.hash))}
    <li style={wear(who.get(turn.holder))}>
      <i class="weave"></i>
      <h2>{who.get(turn.holder).name}</h2>
      <p class="quiet">{begin(turn)}, {date(turn.started_at)}</p>
      {#each turn.chapters as chapter (key(chapter.hash))}
        <article>
          {#if chapter.photo}<Photo hash={chapter.photo} alt={`Photo from ${who.get(turn.holder).name}`} />{/if}
          {#if chapter.text}<p>{chapter.text}</p>{/if}
          {#if chapter.place}<p class="quiet">{chapter.place}</p>{/if}
          {#if chapter.late}<p class="quiet">Added after the object had moved on</p>{/if}
        </article>
      {:else}
        <p class="quiet">No chapters yet</p>
      {/each}
    </li>
  {/each}
</ol>

<p class="tag-link"><a href={`${location.hash.split("/").slice(0, 3).join("/")}/tag`}>Tag for this object</a></p>

{#if canTakeBack}
  <section>
    {#if panel === "back"}
      <Action run={takeBack} label="Take it back" working="Taking it back…">
        <p>The story continues with you, and {list(current.filter((t) => key(t.holder) !== me).map((t) => who.get(t.holder).name))} can't add to it any more. Use this if the object is lost or stuck.</p>
      </Action>
    {:else}
      <button class="quiet" onclick={() => toggle("back")}>Lost or stuck?</button>
    {/if}
  </section>
{/if}
