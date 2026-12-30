// Two desktop copies, including closing one and catching up later.
import { openCopy, shot, step, test } from "./devices.mjs";
import { story } from "./story.mjs";

await test(async () => {
  let [ana, ben] = await Promise.all([openCopy("ana", 1), openCopy("ben", 2)]);
  await story(ana, ben, { shot, step });

  await step("the tag's code opens the object, and a wrong code doesn't", async () => {
    await ana.press("Tag for this object");
    const code = await ana.until("the code", `return document.querySelector(".tag .code")?.innerText`);
    await shot(ana, "7-tag");
    await ben.press("Harbour friends");
    await ben.press("Scan a tag");
    await ben.sees("No camera could be opened");
    await ben.type("code", "000-000");
    await ben.press("Open object");
    await ben.sees("isn't in any of your groups");
    await ben.type("code", code.toLowerCase());
    await ben.press("Open object");
    await ben.sees("New strings on");
  });

  await step("Ana closes the app; Ben can still use it alone", async () => {
    await ana.close();
    await ben.press("Hand over");
    await ben.press("Ana");
    await ben.until("the hand over form", `document.querySelector("form button").click(); return true`);
    await ben.sees("Waiting for Ana to accept", 60);
  });

  await step("Ana comes back, still a member, and catches up", async () => {
    ana = await openCopy("ana", 1);
    await ana.press("Harbour friends");
    await ana.sees("Ben is handing this to you", 60);
    await shot(ana, "6-catch-up");
    await ana.press("Blue guitar");
    await ana.press("I have it");
    await ben.sees("Ana has had it for", 60);
  });
});
