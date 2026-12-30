// Works a copy of the app the way a person does: finds things by their visible words, clicks, types.
// `page.js` runs script in the app's window; both the desktop and phone drivers provide it.
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

export class Person {
  constructor(name, page) {
    this.name = name;
    this.page = page;
  }

  async until(what, script, seconds = 30) {
    const end = Date.now() + seconds * 1000;
    let last;
    while (Date.now() < end) {
      try {
        const result = await this.page.js(script);
        if (result) return result;
      } catch (e) {
        last = e;
      }
      await sleep(250);
    }
    const seen = await this.page.js("return document.body.innerText").catch(() => "(no window)");
    throw new Error(`${this.name}: gave up waiting for ${what}${last ? ` (${last.message})` : ""}. On screen:\n${seen}`);
  }

  sees(text, seconds) {
    return this.until(`"${text}"`, `return document.body.innerText.includes(${JSON.stringify(text)})`, seconds);
  }

  async lacks(text) {
    if (await this.page.js(`return document.body.innerText.includes(${JSON.stringify(text)})`)) {
      throw new Error(`${this.name} should not see "${text}"`);
    }
  }

  press(text) {
    return this.until(`a "${text}" button`, `
      const all = [...document.querySelectorAll("button, a, label.pick")];
      const it = all.find((e) => !e.disabled && e.innerText.trim() === ${JSON.stringify(text)})
        ?? all.find((e) => !e.disabled && e.innerText.trim().startsWith(${JSON.stringify(text)}));
      it?.click(); return !!it;`);
  }

  type(id, text) {
    return this.until(`the ${id} box`, `
      const box = document.getElementById(${JSON.stringify(id)});
      if (!box) return false;
      box.value = ${JSON.stringify(text)};
      box.dispatchEvent(new Event("input", { bubbles: true })); return true;`);
  }

  /** Pick a large, detailed, made-up picture in the open form, as if from the device's files. */
  async pickPhoto() {
    await this.until("the photo picker", `
      const input = document.querySelector(".from-files");
      if (!input) return false;
      const c = document.createElement("canvas"); c.width = 2400; c.height = 1800;
      const pen = c.getContext("2d");
      for (let i = 0; i < 9000; i++) {
        pen.fillStyle = "hsl(" + (i * 47 % 360) + " 70% " + (30 + i % 50) + "%)";
        pen.fillRect(i * 7919 % 2400, i * 104729 % 1800, 90, 60);
      }
      const bytes = Uint8Array.from(atob(c.toDataURL("image/png").split(",")[1]), (x) => x.charCodeAt(0));
      const files = new DataTransfer(); files.items.add(new File([bytes], "big.png", { type: "image/png" }));
      input.files = files.files; input.dispatchEvent(new Event("change", { bubbles: true })); return true;`);
    await this.sees("Remove photo");
  }

  /** Wait until this many photos are really drawn, not just present as broken images. */
  seesPhotos(count, seconds) {
    return this.until(`${count} photos`, `
      return [...document.querySelectorAll("img.photo, img.thumb")].filter((i) => i.complete && i.naturalWidth > 100).length >= ${count}`, seconds);
  }

  read(id) {
    return this.until(`the ${id} box`, `return document.getElementById(${JSON.stringify(id)})?.value`);
  }
}
