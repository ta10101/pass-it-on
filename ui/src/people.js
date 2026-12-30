import { key, me } from "./holochain.js";

// Each colour with the ink that reads best on it.
const COLOURS = [
  ["#ff5533", "#000"],
  ["#2438ff", "#fff"],
  ["#ffc400", "#000"],
  ["#00c48c", "#000"],
  ["#ff8fcf", "#000"],
  ["#6a1fc9", "#fff"],
  ["#7fd0ff", "#000"],
  ["#0a5c3c", "#fff"],
];

// Woven patterns, so nobody has to be told apart by colour alone: [picture, size].
const WEAVES = [
  (ink) => [`repeating-linear-gradient(115deg, ${ink} 0 5px, transparent 5px 14px)`, "auto"],
  (ink) => [`radial-gradient(circle, ${ink} 3px, transparent 3.5px)`, "14px 14px"],
  (ink) => [`conic-gradient(from 135deg at 50% 0, ${ink} 90deg, transparent 0)`, "16px 8px"],
  (ink) => [`conic-gradient(${ink} 25%, transparent 0 50%, ${ink} 0 75%, transparent 0)`, "14px 14px"],
  (ink) => [`linear-gradient(90deg, ${ink} 35%, transparent 0)`, "12px 100%"],
];
const NOBODY = { colour: "#d5d5d5", ink: "#000", weave: 4 };

/** A colour and a woven pattern. The pair only repeats after 40 people. */
const look = (i) => {
  const [colour, ink] = COLOURS[i % COLOURS.length];
  return { colour, ink, weave: (i + Math.floor(i / COLOURS.length)) % WEAVES.length };
};

/** Styles that dress an element in someone's colours. */
export function wear({ colour, ink, weave }) {
  const [picture, size] = WEAVES[weave](ink);
  return `--colour: ${colour}; --ink: ${ink}; --weave: ${picture}; --weave-size: ${size}`;
}

/** A steady look for something that isn't a person, such as a group. */
export const lookFor = (text) => look([...text].reduce((sum, c) => sum + c.charCodeAt(0), 0) % 40);

/** Names and colours for a group's members. Same colours on every device. */
export function people(members) {
  const known = new Map();
  members.forEach(({ key: hash, nickname }, i) => {
    const id = key(hash);
    // Anyone can pick any nickname, so tell namesakes apart by their key.
    const shared = members.filter((m) => m.nickname === nickname).length > 1;
    known.set(id, {
      id,
      name: shared ? `${nickname} (${id.slice(5, 9)})` : nickname,
      hash,
      ...look(i),
    });
  });
  return {
    all: [...known.values()],
    get: (hash) => {
      const id = typeof hash === "string" ? hash : key(hash);
      return known.get(id) ?? { id, name: "Someone new", ...NOBODY };
    },
    /** "You" for yourself. */
    call: (hash) => (key(hash) === me ? "You" : known.get(key(hash))?.name ?? "Someone new"),
  };
}

export function howLong(micros) {
  const minutes = Math.max(0, (Date.now() - Number(micros) / 1000) / 60000);
  const units = [[60 * 24, "day"], [60, "hour"], [1, "minute"]];
  for (const [size, unit] of units) {
    const n = Math.floor(minutes / size);
    if (n >= 1) return `${n} ${unit}${n === 1 ? "" : "s"}`;
  }
  return "a moment";
}

export const date = (micros) =>
  new Date(Number(micros) / 1000).toLocaleDateString(undefined, { dateStyle: "medium" });

export const list = (names) =>
  names.length < 2 ? names.join("") : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`;
