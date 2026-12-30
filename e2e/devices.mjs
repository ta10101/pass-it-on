// Starts desktop copies on a private local network, driven through WebKit's own test driver.
import { spawn } from "node:child_process";
import { mkdtempSync, mkdirSync, openSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Person } from "./ui.mjs";

export const work = mkdtempSync("/tmp/pio-e2e.");
export const shots = process.env.SHOTS ?? work;
const app = new URL("../src-tauri/target/debug/pass-it-on", import.meta.url).pathname;
export const port = Number(process.env.BOOTSTRAP_PORT ?? 18890 + Math.floor(Math.random() * 500) * 4);
export const host = process.env.INTERNAL_IP ?? "127.0.0.1";
const running = [];
const opened = [];
const env = { ...process.env, INTERNAL_IP: host, BOOTSTRAP_PORT: String(port), TAURI_AUTOMATION: "true", TAURI_WEBVIEW_AUTOMATION: "true" };

export function start(name, command, args, extra = {}) {
  const log = openSync(join(work, `${name}.log`), "a");
  const child = spawn(command, args, { env: { ...env, ...extra }, stdio: ["ignore", log, log], detached: true });
  running.push(child);
  return child;
}
/** Whether a program using this data folder is still running. */
const inUse = (dir) => readdirSync("/proc").some((pid) => {
  try { return /^\d+$/.test(pid) && readFileSync(`/proc/${pid}/comm`, "utf8").startsWith("pass-it-on") && readFileSync(`/proc/${pid}/environ`, "utf8").includes(dir); }
  catch { return false; }
});
export const stop = (child) => { try { process.kill(-child.pid, "SIGKILL"); } catch { /* already gone */ } };

async function wire(base, method, path, body) {
  const reply = await fetch(base + path, { method, headers: body && { "Content-Type": "application/json" }, body: body && JSON.stringify(body), signal: AbortSignal.timeout(60000) });
  const { value } = await reply.json();
  if (!reply.ok) throw new Error(value?.message || value?.error || reply.status);
  return value;
}

export async function openCopy(name, slot) {
  const home = join(work, name);
  mkdirSync(home, { recursive: true });
  const base = `http://127.0.0.1:${port + slot}`;
  const driver = start(name, "WebKitWebDriver", [`--port=${port + slot}`], { PIO_DATA_DIR: join(home, "hc"), XDG_DATA_HOME: join(home, "data"), XDG_CACHE_HOME: join(home, "cache") });
  for (let i = 0; ; i++) {
    try { await fetch(`${base}/status`); break; } catch (e) { if (i > 50) throw e; await new Promise((r) => setTimeout(r, 100)); }
  }
  const { sessionId } = await wire(base, "POST", "/session", { capabilities: { alwaysMatch: { "webkitgtk:browserOptions": { binary: app, args: [] } } } });
  const session = `/session/${sessionId}`;
  const person = new Person(name, {
    js: (script) => wire(base, "POST", `${session}/execute/sync`, { script, args: [] }),
    shot: () => wire(base, "GET", `${session}/screenshot`),
  });
  opened.push(person);
  person.close = async () => { await wire(base, "DELETE", session).catch(() => {}); stop(driver); while (inUse(join(home, "hc"))) await new Promise((r) => setTimeout(r, 100)); };
  return person;
}

export const shot = async (person, name) => writeFileSync(join(shots, `${name}.png`), Buffer.from(await person.page.shot(), "base64"));
export const step = async (what, run) => {
  const began = Date.now();
  await run();
  console.log(`ok   ${what} (${((Date.now() - began) / 1000).toFixed(1)}s)`);
};


/** Start the meeting server, run a test, and always clean up. */
export async function test(run) {
  process.once("SIGTERM", () => {
    console.log("FAILED ran out of time");
    running.forEach(stop);
    process.exit(1);
  });
  try {
    start("server", "kitsune2-bootstrap-srv", ["--listen", `${host === "127.0.0.1" ? host : "0.0.0.0"}:${port}`]);
    await run();
    console.log("PASSED");
  } catch (error) {
    console.log(`FAILED ${error.message}\nlogs: ${work}`);
    for (const person of opened) {
      console.log(`--- ${person.name} sees:\n${await person.page.js("return document.body.innerText").catch(() => "(closed)")}`);
    }
    process.exitCode = 1;
  } finally {
    running.forEach(stop);
  }
  process.exit();
}
