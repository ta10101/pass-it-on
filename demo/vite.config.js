// The real screens from ui/, with a pretend Holochain behind them.
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
const site = process.env.VERCEL_PROJECT_PRODUCTION_URL;

export default defineConfig({
  root: at("."),
  plugins: [
    svelte(),
    // Link previews need the picture's full address.
    { name: "site", transformIndexHtml: (html) => html.replaceAll("%SITE%", site ? `https://${site}` : "") },
  ],
  resolve: { alias: { "@holochain/client": at("./holochain.js") } },
  build: { target: "es2022" },
  server: { fs: { allow: [at("..")] } },
});
