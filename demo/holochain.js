// A pretend Holochain with made-up friends, so people can try the screens in a browser. It stands
// in for @holochain/client. Nothing is sent anywhere: it all lives in this tab until it's reloaded.
export const encodeHashToBase64 = (bytes) =>
  "u" + btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_");

const same = (a, b) => encodeHashToBase64(a) === encodeHashToBase64(b);

// The same ids every time, so an object's address still works after a reload.
let last = 7;
const byte = () => (last = (last * 48271) % 2147483647) & 255;
const hash = (kind) => Uint8Array.from([132, kind, 36, ...Array.from({ length: 36 }, byte)]);
const actionHash = () => hash(41);

const names = ["Ana", "Ben", "Cal", "Dilnoza", "Femi", "Gus", "Hanneke", "Ivy", "Jo"];
const people = Object.fromEntries(names.map((name) => [name, hash(32)]));
const me = people.Ana;
const daysAgo = (days) => (Date.now() - days * 864e5) * 1000;

const photos = new Map();
function keepPhoto(photo) {
  const id = hash(33);
  photos.set(encodeHashToBase64(id), photo);
  return id;
}

const chapter = ({ text, place = null, photo = null }, days) => ({
  hash: actionHash(), text, place, photo: photo && keepPhoto(photo), written_at: daysAgo(days), late: false,
});
const turn = (holder, start, previous, days, chapters = []) => ({
  hash: actionHash(), holder, start, previous, started_at: daysAgo(days), offers: [],
  chapters: chapters.map((c) => chapter(c, days)),
});

function story(name, photo, ...past) {
  const turns = [];
  for (const [who, days, ...chapters] of past) {
    const before = turns.at(-1);
    before?.offers.push({ hash: actionHash(), to: people[who], offered_at: daysAgo(days), accepted: true });
    turns.push(turn(people[who], before ? "Accepted" : "Created", before?.hash ?? null, days, chapters));
  }
  return {
    object: turns[0].hash, name, photo: photo && keepPhoto(photo), creator: turns[0].holder,
    turns, current: [turns.at(-1).hash], split: false, incomplete: false,
  };
}

const tent = story("The tent that leaks a little on the left", null, ["Ben", 12, { text: "Sleep on the right." }]);
tent.turns[0].offers.push({ hash: actionHash(), to: me, offered_at: daysAgo(0), accepted: false });

const umbrella = story("Umbrella", null, ["Ana", 9], ["Ben", 4]);
umbrella.turns.push(turn(people.Gus, "Accepted", umbrella.turns[0].hash, 4));
umbrella.current.push(umbrella.turns[2].hash);
umbrella.split = true;

const groups = [
  {
    name: "Harbour friends",
    members: names.map((nickname) => ({ key: people[nickname], nickname })),
    objects: [
      story("Blue guitar", "/guitar.jpg",
        ["Ana", 92, { text: "Found it in the attic. Two strings missing, still sounds lovely.", place: "Old town" }],
        ["Ben", 61,
          { text: "New strings on. Played it on the pier until the rain came.", place: "The pier", photo: "/pier.jpg" },
          { text: "My neighbour asked me to stop. Then asked what song it was." }],
        ["Dilnoza", 30, { text: "Took it to my sister's wedding. Nobody could play, everybody tried.", place: "Lakeside" }],
        ["Cal", 3, { text: "Learning my first chord. It is G. It is always G." }]),
      story("Lucky coin", null,
        ["Femi", 40, { text: "Heads, I keep it. Tails, you get it." }],
        ["Gus", 22],
        ["Ana", 5, { text: "Won a raffle. Coincidence?" }]),
      tent,
      umbrella,
      story("Soup cookbook", null,
        ["Ivy", 200, { text: "Page 40 is the good one." }],
        ["Jo", 150], ["Hanneke", 100, { text: "Sorry about the stain. It was page 40." }], ["Femi", 70],
        ["Ivy", 20, { text: "Back home for a while." }]),
    ],
  },
  { name: "Cousins", members: ["Ana", "Ivy"].map((nickname) => ({ key: people[nickname], nickname })), objects: [] },
];

const newSeed = () => encodeHashToBase64(crypto.getRandomValues(new Uint8Array(33))).slice(1, 44);
for (const group of groups) group.seed = newSeed();

const find = (group, object) => group.objects.find((o) => same(o.object, object));
const currentTurns = (object) => object.turns.filter((t) => object.current.some((h) => same(h, t.hash)));

function accept(group, offerHash) {
  for (const object of group.objects) {
    for (const from of object.turns) {
      const offer = from.offers.find((o) => same(o.hash, offerHash));
      if (!offer || offer.accepted) continue;
      offer.accepted = true;
      const next = turn(offer.to, "Accepted", from.hash, 0);
      // Two people accepting the same turn splits the story, just like in the real app.
      object.current = [...object.current.filter((h) => !same(h, from.hash)), next.hash];
      object.split = object.current.length > 1;
      object.turns.push(next);
      return next.hash;
    }
  }
  throw new Error("That offer is no longer there");
}

const functions = {
  list_members: (group) => group.members,
  list_objects: (group) => group.objects,
  set_nickname: (group, nickname) => void group.members.push({ key: me, nickname }),
  async get_photo(_, id) {
    const photo = photos.get(encodeHashToBase64(id));
    if (typeof photo !== "string") return photo ?? null;
    return { mime: "image/jpeg", data: new Uint8Array(await (await fetch(photo)).arrayBuffer()) };
  },
  create_object(group, { name, photo }) {
    const created = turn(me, "Created", null, 0);
    group.objects.push({
      object: created.hash, name, photo: photo && keepPhoto(photo), creator: me,
      turns: [created], current: [created.hash], split: false, incomplete: false,
    });
    return created.hash;
  },
  add_chapter(group, { object, ...words }) {
    currentTurns(find(group, object)).findLast((t) => same(t.holder, me)).chapters.push(chapter(words, 0));
  },
  offer(group, { object, to }) {
    const offer = { hash: actionHash(), to, offered_at: daysAgo(0), accepted: false };
    currentTurns(find(group, object)).findLast((t) => same(t.holder, me)).offers.push(offer);
    // Made-up friends are always in, and always say yes. An offer that was taken back is ignored.
    setTimeout(() => {
      const still = currentTurns(find(group, object)).some((t) => t.offers.includes(offer));
      if (still) accept(group, offer.hash);
    }, 2000);
  },
  accept,
  take_back(group, hash) {
    const object = find(group, hash);
    const next = turn(me, "TakenBack", object.current[0], 0);
    object.turns.push(next);
    object.current = [next.hash];
    object.split = false;
  },
};

export const AppWebsocket = {
  connect: async () => ({
    myPubKey: me,
    appInfo: async () => ({
      cell_info: {
        group: groups.map(({ name, seed }, i) => ({
          type: "cloned",
          value: { enabled: true, clone_id: `group.${i}`, name, dna_modifiers: { network_seed: seed } },
        })),
      },
    }),
    createCloneCell: async ({ name, modifiers }) => {
      groups.push({ name, seed: modifiers.network_seed, members: [], objects: [] });
      return { clone_id: `group.${groups.length - 1}` };
    },
    // Copied, because the real one always returns fresh data and the screens rely on that.
    callZome: async ({ role_name, fn_name, payload }) =>
      structuredClone(await functions[fn_name](groups[role_name.split(".")[1]], payload)),
  }),
};
