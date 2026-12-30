<script>
  import { encode } from "uqr";

  let { text, label } = $props();
  let qr = $derived(encode(text, { ecc: "M", border: 3 }));
  let dots = $derived(
    qr.data.flatMap((row, y) => row.map((on, x) => (on ? `M${x} ${y}h1v1h-1z` : ""))).join(""),
  );
</script>

<svg class="qr" viewBox={`0 0 ${qr.size} ${qr.size}`} role="img" aria-label={label} shape-rendering="crispEdges">
  <rect width={qr.size} height={qr.size} fill="white" />
  <path d={dots} fill="black" />
</svg>
