/** Waits until `check` gives something, and returns it. */
export async function until(what, check, seconds = 15) {
  for (const end = Date.now() + seconds * 1000; Date.now() < end; ) {
    const found = await check();
    if (found) return found;
    await new Promise((done) => setTimeout(done, 10));
  }
  throw new Error(`Waited ${seconds} s for: ${what}`);
}
