// Builds the pages into window/dist. A file that stays the same is not touched, so Cargo has nothing to rebuild.
import { existsSync, globSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { build } from 'vite';

const WINDOW = join(import.meta.dirname, '..', 'window');
const OUT = join(WINDOW, 'dist');

const { output } = await build({ root: WINDOW, build: { write: false } });
const files = new Map(output.map((file) => [join(OUT, file.fileName), Buffer.from(file.code ?? file.source)]));

for (const old of globSync('**/*.*', { cwd: OUT }).map((name) => join(OUT, name))) if (!files.has(old)) rmSync(old);
for (const [file, content] of files) {
  if (existsSync(file) && readFileSync(file).equals(content)) continue;
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
}
