// Everything that talks to Holochain. Each group is a private copy of the "group" network, told
// apart by a secret seed. An invite is that seed plus the group's name.
import { AppWebsocket, encodeHashToBase64 } from "@holochain/client";

const ROLE = "group";
const INVITE = "passiton1.";
const TAG = "passiton1-tag.";
export const MAX_GROUP_NAME = 60;

let client;
export let me = "";

export async function connect() {
  client = await AppWebsocket.connect();
  me = encodeHashToBase64(client.myPubKey);
}

export async function listGroups() {
  const { cell_info } = await client.appInfo();
  return (cell_info[ROLE] ?? [])
    .filter((cell) => cell.type === "cloned" && cell.value.enabled)
    .map(({ value }) => ({
      id: value.clone_id,
      name: value.name,
      seed: value.dna_modifiers.network_seed,
    }))
    .sort((a, b) => a.id.localeCompare(b.id, "en", { numeric: true }));
}

const toBase64Url = (bytes) =>
  btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");

const fromBase64Url = (text) =>
  Uint8Array.from(atob(text.replace(/-/g, "+").replace(/_/g, "/")), (c) => c.charCodeAt(0));

export function inviteFor({ name, seed }) {
  return INVITE + toBase64Url(new TextEncoder().encode(JSON.stringify([name, seed])));
}

export function readInvite(text) {
  const invite = text.replace(/\s/g, "");
  if (!invite.startsWith(INVITE)) throw new Error(`An invite starts with ${INVITE}`);
  try {
    const bytes = fromBase64Url(invite.slice(INVITE.length));
    const [name, seed] = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    if (/^[\w-]{43}$/.test(seed) && name.trim() && name.length <= MAX_GROUP_NAME) {
      return { name, seed };
    }
  } catch {
    // Falls through to the message below.
  }
  throw new Error("That invite is incomplete. Copy all of it and try again.");
}

async function openGroup(name, seed) {
  const cell = await client.createCloneCell({
    role_name: ROLE,
    modifiers: { network_seed: seed },
    name,
  });
  return cell.clone_id;
}

export function startGroup(name) {
  return openGroup(name.trim(), toBase64Url(crypto.getRandomValues(new Uint8Array(32))));
}

export async function joinGroup(invite) {
  const { name, seed } = readInvite(invite);
  const known = (await listGroups()).find((group) => group.seed === seed);
  return known ? known.id : openGroup(name, seed);
}

export async function call(group, fn_name, payload = null) {
  try {
    return await client.callZome({ role_name: group, zome_name: "journey", fn_name, payload });
  } catch (error) {
    throw new Error(explain(String(error?.message ?? error)), { cause: error });
  }
}

/** Pull our own message out of Holochain's error text. */
function explain(text) {
  const ours =
    /Guest\(\\*"(.+?)\\*"\)/.exec(text) ?? /Validation failed while committing: ([^"\\]+)/.exec(text);
  return ours ? `${ours[1].trim()}.` : `That didn't work. Details: ${text.slice(0, 300)}`;
}

export const key = encodeHashToBase64;

// A tag names an object and nothing else. It holds no group secret, so it's useless to a stranger.
export const tagFor = (object) => TAG + key(object);

const LETTERS = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"; // no I, L, O or U, which get misread

/** The code written under a tag, for when it can't be scanned: six characters from the object's id. */
export function shortCode(object) {
  const [a, b, c, d] = object.slice(3);
  const bits = ((a << 24) | (b << 16) | (c << 8) | d) >>> 2;
  const code = [25, 20, 15, 10, 5, 0].map((shift) => LETTERS[(bits >>> shift) & 31]).join("");
  return `${code.slice(0, 3)}-${code.slice(3)}`;
}

const tidy = (code) =>
  code.toUpperCase().replace(/[^0-9A-Z]/g, "").replace(/O/g, "0").replace(/[IL]/g, "1");

/** What a scanned QR code is: an invite, a tag, or null for anything else. */
export function readCode(text) {
  if (text.startsWith(INVITE)) {
    try {
      return { invite: text, name: readInvite(text).name };
    } catch {
      return null;
    }
  }
  const id = text.startsWith(TAG) ? text.slice(TAG.length) : "";
  return /^uhCkk[\w-]{48}$/.test(id) ? { object: id } : null;
}

/** Find an object by its tag or short code, in every group this device belongs to. */
export async function findObject({ object, code }) {
  const found = [];
  for (const group of await listGroups()) {
    for (const journey of await call(group.id, "list_objects")) {
      const matches = object
        ? key(journey.object) === object
        : tidy(shortCode(journey.object)) === tidy(code);
      if (matches) found.push(`#/${group.id}/${key(journey.object)}`);
    }
  }
  if (found.length > 1) throw new Error("Two of your objects share that code. Scan the tag instead.");
  if (!found.length) {
    throw new Error("That object isn't in any of your groups, or hasn't reached this device yet.");
  }
  return found[0];
}

const photos = new Map();

/** An address the page can show a photo from, or null if the photo hasn't arrived yet. */
export async function photoUrl(group, hash) {
  const id = `${group}/${key(hash)}`;
  if (!photos.has(id)) {
    const photo = await call(group, "get_photo", hash);
    if (!photo) return null;
    photos.set(id, URL.createObjectURL(new Blob([photo.data], { type: photo.mime })));
  }
  return photos.get(id);
}
