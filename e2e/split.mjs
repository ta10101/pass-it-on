// Three desktop copies: an object accepted by two people, then taken back.
import { openCopy, shot, step, test } from "./devices.mjs";

const offer = async (from, to) => {
  await from.press("Hand over");
  await from.press(to);
  await from.until("the hand over form", `document.querySelector("form button").click(); return true`);
  await from.sees("to accept");
};

await test(async () => {
  const [ana, ben, cal] = await Promise.all([openCopy("ana", 1), openCopy("ben", 2), openCopy("cal", 3)]);

  await step("three people join one group", async () => {
    await ana.type("group-name", "Harbour friends");
    await ana.press("Start group");
    await ana.type("nickname", "Ana");
    await ana.press("Join in");
    await ana.type("object-name", "Blue guitar");
    await ana.press("Add object");
    await ana.press("Harbour friends");
    const invite = await ana.read("invite-out");
    for (const [person, name] of [[ben, "Ben"], [cal, "Cal"]]) {
      await person.type("invite", invite);
      await person.press("Join group");
      await person.type("nickname", name);
      await person.press("Join in");
    }
    for (const person of [ben, cal]) {
      await person.sees("Blue guitar", 60);
      await person.press("Blue guitar");
    }
    await ana.sees("Cal", 60);
    await ana.sees("Ben", 60);
    await ana.press("Blue guitar");
  });

  await step("Ana offers it to both, both accept, and the story splits", async () => {
    await offer(ana, "Ben");
    await offer(ana, "Cal");
    // Both must have the offer before either accepts, or the second would find it already gone.
    await Promise.all([ben, cal].map((p) => p.sees("Ana is handing this to you", 60)));
    await Promise.all([ben, cal].map((p) => p.press("I have it")));
    await ana.sees("This story split", 60);
    await ana.sees("Take it back to bring the story together");
    await ben.sees("Ana can take it back", 60);
    await shot(ana, "8-split");
  });

  await step("Ana takes it back, and the story is one again for everyone", async () => {
    await ana.press("Lost or stuck?");
    await ana.press("Take it back");
    await ana.sees("You have had it for");
    await ana.sees("Took it back");
    for (const person of [ben, cal]) {
      await person.sees("Ana has had it for", 60);
      await person.lacks("Add chapter");
    }
    const times = await ana.page.js(`return document.body.innerText.split("Took it back").length - 1`);
    if (times !== 1) throw new Error(`the take-back shows ${times} times`);
    await shot(ana, "9-taken-back");
  });

  await step("Ana hands it on again, and it stays one story", async () => {
    await offer(ana, "Cal");
    await cal.press("I have it");
    await ana.sees("Cal has had it for", 60);
    await ben.sees("Cal has had it for", 60);
    await ana.lacks("This story split");
  });
});
