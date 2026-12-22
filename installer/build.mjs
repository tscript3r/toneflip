// Builds both programs and puts them into one installer. Run: npm run installer
import { execSync } from 'node:child_process';
import { globSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { libraries } from './libraries.mjs';
import { licencePage } from './licence-page.mjs';

const ROOT = join(import.meta.dirname, '..');
const run = (command) => execSync(command, { cwd: ROOT, stdio: 'inherit' });

const places = [
  `${process.env.LOCALAPPDATA}/tauri/NSIS*/makensis.exe`,
  `${process.env['ProgramFiles(x86)']}/NSIS/makensis.exe`,
];
const makensis = process.env.MAKENSIS ?? globSync(places.map((place) => place.replaceAll('\\', '/')))[0];
if (!makensis)
  throw new Error('NSIS 3 is missing. Get it from https://nsis.sourceforge.io or set MAKENSIS to makensis.exe.');

const version = /^version = "(.+)"$/m.exec(readFileSync(join(ROOT, 'Cargo.toml'), 'utf8'))[1];
const folder = join(ROOT, 'target', 'installer');
mkdirSync(folder, { recursive: true });
writeFileSync(join(folder, 'licences.html'), licencePage(libraries()));
run('node scripts/build-interface.mjs');
run('cargo build --release --locked --workspace --features toneflip-window/release');
const output = join(folder, `Toneflip-${version}-setup.exe`);
run(`"${makensis}" /V2 /WX "/DVERSION=${version}" "/DOUTPUT=${output}" installer/toneflip.nsi`);
console.log(output);
