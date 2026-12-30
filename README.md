# Pass it on

An app for things that travel between friends.

A guitar, a book, a lucky coin. Whoever has it adds a bit to its story, then hands it to the next
person. The whole screen turns the colour of whoever has it now.

**[Try the demo in your browser](https://pass-it-on-demo.vercel.app)**. It has the real screens, with made-up friends.

![Four screens: the opening title, a group's objects, a guitar's story, and accepting a handover](docs/screens.png)

<sub>Shown with sample stories.</sub>

> **Status: early test version.** There is nothing to download yet. You can build it and try two
> copies on one computer. It hasn't been tested on a real phone or over the internet, so don't use
> it for anything you want to keep.

## What it does

- **Private groups.** Start one, then invite people with a QR code or a line of text.
- **Stories.** Whoever has an object adds words, photos and a rough place.
- **Two-step handover.** One person offers, the other taps "I have it". Only then does it change hands.
- **Tags.** Print a QR tag for an object. Members scan it to open its story. Anyone else sees only
  what's printed.
- **Lost or stuck?** Whoever added an object can take it back.
- **Works offline.** Changes catch up when members' devices are next online together.

There's no account to make: no email, phone number or password. You pick a nickname in each group.

## Install

### On a phone

Not available yet. When there is a tested Android version, it will be on this repository's
[Releases](../../releases) page. There is no iPhone version.

### Try it on Linux, or on Windows with WSL 2

You need [Nix](https://nixos.org/download/), about 25 GB of free disk space, and patience: the first
build compiles a lot. On Windows, use Ubuntu in WSL 2 and keep the project in your
Linux home folder.

1. Get the code:

   ```bash
   git clone https://github.com/ta10101/pass-it-on.git
   cd pass-it-on
   ```

2. Open the Holochain dev shell:

   ```bash
   nix --extra-experimental-features "nix-command flakes" develop --accept-flake-config
   ```

   This downloads ready-made tools from Holochain's official cache.

3. Build the app and open two copies:

   ```bash
   npm run try
   ```

4. In one window, start a group and pick a nickname. Copy the invite from the group's page, then
   paste it into the other window under **Join a group**.

What you add is kept in `try-data/`. Delete that folder to start again.

### Build the Android test version

This makes an app for the Android **emulator** on an Intel or AMD computer. It only connects to a
test server on your own computer, so it isn't useful to send to anyone.

After building the rules once in the shell above (`npm ci && npm run build:rules`), leave that shell
with `exit` and run:

```bash
nix --extra-experimental-features "nix-command flakes" develop --accept-flake-config .#android
bash scripts/android.sh
```

The build downloads parts of the Android SDK, which come under Google's licence terms.

## Your data

- A group's stories are stored on its members' devices. There's no central database.
- Everyone in a group keeps a copy of what you add. **It can't be edited or deleted afterwards.**
- Anyone with a group's invite can join and see everything, and an invite can't be cancelled.
- Photos are shrunk before they're saved, which also removes hidden details such as where they
  were taken.
- There's no account recovery. If you lose your device, you join again as a new member.
- Devices need a small server to find each other. Test builds use one on your own computer. Release
  builds would currently use Holochain's public test servers, which must be replaced before a real
  release.

## How it works

Pass it on is built with [Holochain](https://www.holochain.org/) 0.7. Each group is its own private
network, and every member's device checks the same rules, such as "only the person who has the object
can add to its story".

| Folder | What's in it |
|---|---|
| `dnas/` | The shared rules, the app's functions and their tests (Rust) |
| `ui/` | The screens (Svelte) |
| `src-tauri/` | The desktop and Android app around them (Tauri) |
| `demo/` | The browser demo: the same screens with a pretend network and made-up friends |
| `e2e/` | Tests that click through the real app |

Run the tests inside the dev shell, after `npm run try` has built everything:

```bash
npm test          # the rules
npm run test:app  # two and three copies of the app, clicked through like a person would
```

## Known limits

- It can't stop someone offering the same object to two people while offline. If both accept, the app
  shows that the story split, and whoever added the object can take it back.
- It proves that two people confirmed a handover, not that the real object moved.
- Opening the desktop app twice makes the second copy close without a message.

## Licence

[MIT](LICENSE). You can use, change and share the code, as long as you keep the licence notice.
