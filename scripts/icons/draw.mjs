import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

/** Draws SVGs with Microsoft Edge, which is part of Windows, and returns PNG buffers under the same names. */
export function drawPngs(icons) {
  const edge = [process.env['ProgramFiles(x86)'], process.env.ProgramFiles]
    .map((folder) => join(folder ?? '', 'Microsoft', 'Edge', 'Application', 'msedge.exe'))
    .find(existsSync);
  if (!edge) throw new Error('Microsoft Edge was not found.');
  const work = mkdtempSync(join(tmpdir(), 'icons-'));
  try {
    const page = join(work, 'draw.html');
    writeFileSync(
      page,
      `<pre id="out"></pre><script>
const icons = ${JSON.stringify(icons)};
(async () => {
  const lines = [];
  for (const [name, { size, svg }] of Object.entries(icons)) {
    const image = new Image();
    image.src = 'data:image/svg+xml,' + encodeURIComponent(svg);
    await image.decode();
    const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size });
    canvas.getContext('2d').drawImage(image, 0, 0, size, size);
    lines.push(name + ' ' + canvas.toDataURL('image/png').split(',')[1]);
  }
  document.getElementById('out').textContent = lines.join('\\n');
})();
</script>`,
    );
    const dom = execFileSync(
      edge,
      [
        '--headless=new',
        '--disable-gpu',
        '--no-first-run',
        `--user-data-dir=${join(work, 'profile')}`,
        '--virtual-time-budget=20000',
        '--dump-dom',
        pathToFileURL(page).href,
      ],
      { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, stdio: ['ignore', 'pipe', 'ignore'] },
    );
    const lines = /<pre id="out">([^<]*)<\/pre>/.exec(dom)?.[1].trim().split('\n') ?? [];
    const pngs = Object.fromEntries(
      lines.map((line) => line.split(' ')).map(([name, data]) => [name, Buffer.from(data ?? '', 'base64')]),
    );
    const missing = Object.keys(icons).filter((name) => !pngs[name]?.length);
    if (missing.length) throw new Error(`Not drawn: ${missing.join(', ')}`);
    return pngs;
  } finally {
    rmSync(work, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
}
