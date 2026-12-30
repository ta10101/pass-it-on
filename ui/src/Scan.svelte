<script>
  import { onMount } from "svelte";
  import Action from "./Action.svelte";
  import { findObject, joinGroup, readCode } from "./holochain.js";

  let { reload } = $props();
  let video = $state();
  let problem = $state("");
  let blocked = $state("");
  let invite = $state(null);
  let code = $state("");

  onMount(() => {
    let stream;
    let timer;
    let stopped = false;
    const canvas = document.createElement("canvas");
    const pen = canvas.getContext("2d", { willReadFrequently: true });

    async function look(read) {
      if (!invite && !document.hidden && video?.videoWidth) {
        const scale = Math.min(1, 720 / Math.max(video.videoWidth, video.videoHeight));
        canvas.width = video.videoWidth * scale;
        canvas.height = video.videoHeight * scale;
        pen.drawImage(video, 0, 0, canvas.width, canvas.height);
        const { data, width, height } = pen.getImageData(0, 0, canvas.width, canvas.height);
        const text = read(data, width, height, { inversionAttempts: "dontInvert" })?.data;
        if (text) await found(text);
      }
      if (!stopped) timer = setTimeout(() => look(read), 200);
    }

    async function start() {
      try {
        const camera = { video: { facingMode: "environment" } };
        const [{ default: read }, opened] = await Promise.all([
          import("jsqr"),
          navigator.mediaDevices.getUserMedia(camera),
        ]);
        stream = opened;
        if (stopped) return stream.getTracks().forEach((track) => track.stop());
        video.srcObject = stream;
        await video.play();
        look(read);
      } catch (e) {
        blocked =
          e?.name === "NotAllowedError"
            ? "The camera is turned off for this app. Allow it in your device's settings, or type the code below."
            : "No camera could be opened. Type the code below instead.";
      }
    }
    start();
    return () => {
      stopped = true;
      clearTimeout(timer);
      stream?.getTracks().forEach((track) => track.stop());
    };
  });

  async function found(text) {
    const seen = readCode(text);
    if (!seen) {
      problem = "That QR code isn't from Pass it on.";
    } else if (seen.invite) {
      // Joining always takes a tap, so a stray code can't put anyone in a group.
      problem = "";
      invite = seen;
    } else {
      await open(seen).catch((e) => (problem = e.message));
    }
  }

  const open = async (what) => location.replace(await findObject(what));

  async function join() {
    const id = await joinGroup(invite.invite);
    await reload();
    location.replace(`#/${id}`);
  }
</script>

<main class="scan">
  <a class="back" href="#/">All groups</a>
  <h1>Scan a tag or invite</h1>

  {#if invite}
    <Action run={join} label="Join group" working="Joining…">
      <p class="lead">This is an invite to {invite.name}.</p>
    </Action>
  {:else if blocked}
    <p role="alert">{blocked}</p>
  {:else}
    <div class="scanner">
      <!-- svelte-ignore a11y_media_has_caption -->
      <video bind:this={video} playsinline muted aria-label="Camera view"></video>
    </div>
  {/if}
  {#if problem}<p class="error" role="alert">{problem}</p>{/if}

  <section>
    <Action run={() => open({ code })} label="Open object" working="Looking…" ready={code.replace(/[^0-9a-z]/gi, "").length === 6}>
      <label for="code">Or type the code from the tag</label>
      <input id="code" bind:value={code} placeholder="K7Q-2MX" maxlength="9" autocomplete="off" autocapitalize="characters" spellcheck="false" />
    </Action>
  </section>
</main>
