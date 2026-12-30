const LARGEST = 300_000; // bytes. The rules refuse anything over 400,000.

/**
 * Shrink a picture so it travels quickly between phones. Redrawing it also drops everything a
 * camera hides in the file, including where it was taken.
 */
export async function shrink(file) {
  const url = URL.createObjectURL(file);
  try {
    const image = new Image();
    image.src = url;
    try {
      await image.decode();
    } catch {
      throw new Error("That picture can't be opened. Try a JPEG or PNG.");
    }
    const canvas = document.createElement("canvas");
    const pen = canvas.getContext("2d");
    for (let side = 1600; side > 300; side *= 0.75) {
      const scale = Math.min(1, side / Math.max(image.naturalWidth, image.naturalHeight));
      canvas.width = Math.max(1, Math.round(image.naturalWidth * scale));
      canvas.height = Math.max(1, Math.round(image.naturalHeight * scale));
      pen.fillStyle = "white"; // behind see-through pictures
      pen.fillRect(0, 0, canvas.width, canvas.height);
      pen.drawImage(image, 0, 0, canvas.width, canvas.height);
      for (const quality of [0.82, 0.7, 0.55]) {
        const blob = await new Promise((done) => canvas.toBlob(done, "image/jpeg", quality));
        if (blob && blob.size <= LARGEST) {
          return { mime: "image/jpeg", data: new Uint8Array(await blob.arrayBuffer()) };
        }
      }
    }
    throw new Error("That picture can't be made small enough. Try another one.");
  } finally {
    URL.revokeObjectURL(url);
  }
}
