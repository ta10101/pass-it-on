// The same story with Ben on a simulated phone, driven through Android's own web debugging.
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { openCopy, shot, step, test, work } from "./devices.mjs";
import { story } from "./story.mjs";
import { Person } from "./ui.mjs";

const APP = "org.passiton.app";
const adb = (...args) => execFileSync(process.env.ADB ?? "adb", args, { maxBuffer: 1 << 26 });
const shell = (...args) => adb("shell", ...args).toString().trim();
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function openPhone(name) {
  shell("monkey", "-p", APP, "-c", "android.intent.category.LAUNCHER", "1");
  let target;
  for (let i = 0; !target; i++) {
    if (i > 160) throw new Error(`the phone app didn't open:\n${shell("logcat", "-d", "-t", "60", "*:E")}`);
    await pause(250);
    try {
      adb("forward", "tcp:19222", `localabstract:webview_devtools_remote_${shell("pidof", APP)}`);
      target = (await (await fetch("http://127.0.0.1:19222/json")).json()).find((t) => t.type === "page");
    } catch { /* not up yet */ }
  }
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => { socket.onopen = resolve; socket.onerror = reject; });
  const waiting = new Map();
  socket.onmessage = ({ data }) => { const { id, result } = JSON.parse(data); waiting.get(id)?.(result); waiting.delete(id); };
  let last = 0;
  const js = async (script) => {
    const id = ++last;
    const reply = new Promise((resolve, reject) => { waiting.set(id, resolve); setTimeout(() => reject(new Error("no answer from the phone")), 10000); });
    socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params: { expression: `(() => { ${script} })()`, returnByValue: true, userGesture: true } }));
    const { result, exceptionDetails } = await reply;
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  return new Person(name, { js, shot: () => adb("exec-out", "screencap", "-p").toString("base64") });
}

/** Tap something outside the app's own page, such as Android's questions and its camera. */
async function tap(what, pattern) {
  for (let i = 0; i < 20; i++) {
    const screen = adb("exec-out", "uiautomator", "dump", "/dev/tty").toString();
    const found = screen.split("<node").find((n) => pattern.test(n) && !/bounds="\[0,0\]\[0,0\]"/.test(n));
    const [, x1, y1, x2, y2] = found?.match(/bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/)?.map(Number) ?? [];
    if (x2) return shell("input", "tap", String((x1 + x2) / 2), String((y1 + y2) / 2));
    await pause(500);
  }
  throw new Error(`the phone never showed ${what}`);
}

/** Hang the QR code on someone's screen on the wall of the room the phone's camera looks into. */
async function hangOnWall(person) {
  const png = await person.until("a QR code", `
    const svg = document.querySelector("svg.qr");
    if (!svg) return false;
    const size = svg.viewBox.baseVal.width, c = document.createElement("canvas");
    c.width = c.height = size * 12;
    const pen = c.getContext("2d");
    pen.fillStyle = "white"; pen.fillRect(0, 0, c.width, c.height); pen.fillStyle = "black";
    for (const [, x, y] of svg.querySelector("path").getAttribute("d").matchAll(/M(\\d+) (\\d+)/g)) pen.fillRect(x * 12, y * 12, 12, 12);
    return c.toDataURL("image/png").split(",")[1];`);
  const file = join(work, `wall-${Date.now()}.png`);
  writeFileSync(file, Buffer.from(png, "base64"));
  adb("emu", "virtualscene-image", "wall", file);
}
const walkToWall = () => adb("emu", "automation", "play", process.env.WALK);

await test(async () => {
  shell("am", "force-stop", APP);
  shell("pm", "clear", APP);
  let [ana, ben] = await Promise.all([openCopy("ana", 1), openPhone("ben")]);
  await story(ana, ben, {
    shot: (who, name) => shot(who, `phone-${name}`),
    step,
    join: async () => {
      await hangOnWall(ana);
      await ben.press("Scan an invite or tag");
      await tap("the camera question", /While using the app/i);
      walkToWall();
      await ben.until("the camera", `return document.querySelector("video")?.videoWidth > 0`);
      await pause(2500);
      await shot(ben, "phone-7-scanning");
      await ben.sees("This is an invite to Harbour friends", 40);
      await ben.press("Join group");
    },
  });

  await step("Ben adds a chapter with a photo taken by the phone's camera", async () => {
    await ben.press("Add chapter");
    await ben.press("Take photo");
    await tap("the camera", /camera2:id\/shutter_button/);
    await tap("the camera's tick", /camera2:id\/done_button/);
    await ben.sees("Remove photo");
    await ben.press("Save chapter");
    await ben.seesPhotos(3);
    await shot(ben, "phone-8-photo");
    await ana.seesPhotos(3, 60);
  });

  await step("Ben scans the object's tag and its story opens", async () => {
    await ana.press("Tag for this object");
    await hangOnWall(ana);
    await ben.press("Harbour friends");
    await ben.press("Scan a tag");
    await ben.sees("New strings on", 40);
    await ana.press("Blue guitar");
  });

  await step("the tag goes to Android's print screen", async () => {
    await ben.press("Tag for this object");
    await ben.press("Print tag");
    for (let i = 0; !shell("dumpsys", "window").match(/mCurrentFocus.*printspooler/); i++) {
      if (i > 40) throw new Error("the print screen didn't open");
      await pause(250);
    }
    await pause(4000);
    await shot(ben, "phone-9-print");
    shell("input", "keyevent", "BACK");
    await pause(1500);
    shell("input", "keyevent", "BACK");
    await ben.sees("Add chapter");
  });

  await step("the phone's back button goes back, not out", async () => {
    shell("input", "keyevent", "BACK");
    await ben.sees("Add an object");
    await shot(ben, "phone-6-group");
    await ben.press("Blue guitar");
  });

  await step("the phone app is closed and opened again, and remembers everything", async () => {
    shell("am", "force-stop", APP);
    ben = await openPhone("ben");
    await ben.press("Harbour friends");
    await ben.press("Blue guitar");
    await ben.sees("New strings on", 60);
    await ben.press("Hand over");
    await ben.press("Ana");
    await ben.until("the hand over form", `document.querySelector("form button").click(); return true`);
    await ana.press("I have it");
    await ben.sees("Ana has had it for", 60);
  });
  shell("am", "force-stop", APP);
});
