<script>
  // A name set to fill the full width: each line is widened or narrowed until it touches both edges.
  import { untrack } from "svelte";

  let { text, size = 64, most = 3 } = $props();
  let box = $state();
  let probe = $state();
  let lines = $state.raw([]);

  /** Every way to break the words into this many lines, as evenly as possible. */
  function breakInto(words, count, width) {
    if (count === 1) return [words.join(" ")];
    let best;
    for (let i = 1; i <= words.length - count + 1; i++) {
      const tried = [words.slice(0, i).join(" "), ...breakInto(words.slice(i), count - 1, width)];
      const longest = Math.max(...tried.map(width));
      if (!best || longest < best.longest) best = { tried, longest };
    }
    return best.tried;
  }

  function fit() {
    const room = box?.clientWidth;
    if (!room) return;
    const measure = (line, stretch) => {
      probe.style.fontStretch = `${stretch}%`;
      probe.textContent = line;
      return (probe.getBoundingClientRect().width * size) / 100;
    };
    const normal = (line) => measure(line, 100);
    const words = text.trim().split(/\s+/);

    // Pick the number of lines that needs the least squeezing or stretching.
    let chosen;
    for (let count = 1; count <= Math.min(most, words.length); count++) {
      const tried = words.length > 12 ? [text] : breakInto(words, count, normal);
      const strain = Math.max(...tried.map((line) => Math.abs(Math.log(room / normal(line) / 1.1))));
      if (!chosen || strain < chosen.strain) chosen = { tried, strain };
    }

    lines = chosen.tried.map((line) => {
      let low = 50;
      let high = 150;
      for (let i = 0; i < 7; i++) {
        const middle = (low + high) / 2;
        if (measure(line, middle) > room) high = middle;
        else low = middle;
      }
      // Past what the typeface can do, change the size instead.
      const scale = Math.min(1.5, (room / measure(line, low)) * 0.995);
      return { line, stretch: low, size: size * scale };
    });
    probe.textContent = "";
  }

  $effect(() => {
    text;
    size;
    const watcher = new ResizeObserver(() => untrack(fit));
    watcher.observe(box);
    document.fonts.load('900 64px "Anybody Variable"', text).then(() => box && fit());
    return () => watcher.disconnect();
  });
</script>

<span class="stretch" bind:this={box} style:font-size={`${size}px`}>
  <span class="probe" aria-hidden="true" bind:this={probe}></span>
  {#each lines as { line, stretch, size }}<span class="line" style:font-stretch={`${stretch}%`} style:font-size={`${size}px`}>{line}</span>{" "}{:else}{text}{/each}
</span>
