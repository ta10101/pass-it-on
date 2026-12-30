const typeInvite = async (ana, ben) => {
  await ben.type("invite", await ana.read("invite-out"));
  await ben.press("Join group");
};

// The story every device test runs: two people, one group, one object handed over and back.
export async function story(ana, ben, { shot, step, join = typeInvite }) {
  await step("Ana starts a group, picks a nickname and adds an object", async () => {
    await ana.sees("Start a group", 40);
    await shot(ana, "1-start");
    await ana.type("group-name", "Harbour friends");
    await ana.press("Start group");
    await ana.type("nickname", "Ana");
    await ana.press("Join in");
    await ana.type("object-name", "Blue guitar");
    await ana.pickPhoto();
    await ana.press("Add object");
    await ana.press("Add chapter");
    await ana.type("chapter-text", "Found it in the attic. Two strings missing, still sounds lovely.");
    await ana.type("chapter-place", "Old town");
    await ana.pickPhoto();
    await ana.press("Save chapter");
    await ana.sees("Found it in the attic");
    await ana.seesPhotos(2);
  });

  await step("a wrong invite is refused", async () => {
    await ben.sees("Join a group", 40);
    await ben.type("invite", "passiton1.abc");
    await ben.press("Join group");
    await ben.sees("That invite is incomplete");
  });

  await step("Ben joins with the invite and sees the object and its photos", async () => {
    await ana.press("Harbour friends");
    await join(ana, ben);
    await ben.type("nickname", "Ben");
    await ben.press("Join in");
    await ben.sees("Blue guitar", 60);
    await ben.press("Blue guitar");
    await ben.sees("Found it in the attic", 60);
    await ben.seesPhotos(2, 60);
    await ben.lacks("Add chapter");
    await ben.lacks("Hand over");
  });

  await step("Ana hands it to Ben", async () => {
    await ana.sees("Ben", 60);
    await shot(ana, "2-group");
    await ana.press("Blue guitar");
    await ana.press("Hand over");
    await ana.press("Ben");
    await shot(ana, "3-hand-over");
    await ana.until("the hand over form", `document.querySelector("form button").click(); return true`);
    await ana.sees("Waiting for Ben to accept");
  });

  await step("Ben accepts and adds a chapter", async () => {
    await ben.sees("Ana is handing this to you", 60);
    await shot(ben, "4-offer");
    await ben.press("I have it");
    await ben.press("Add chapter");
    await ben.type("chapter-text", "New strings on. Played it on the pier until the rain came.");
    await ben.press("Save chapter");
    await ben.sees("New strings on");
  });

  await step("Ana sees Ben's chapter and can no longer write", async () => {
    await ana.sees("New strings on", 60);
    await ana.lacks("Add chapter");
    await ana.sees("Lost or stuck?");
    await shot(ana, "5-journey");
  });
}
