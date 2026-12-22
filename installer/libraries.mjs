// Finds every library and font that ships with Toneflip, with its licence texts.
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const ROOT = join(import.meta.dirname, '..');
const LICENCE_FILE = /^(licen[cs]e|copying|notice|unlicense|copyright)/i;

/** The licence texts of a package. Texts that a package forgot are in `installer/licences`. */
export function texts(name, licence, folder) {
  const files = readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENCE_FILE.test(entry.name))
    .map(({ name }) => name);
  const mit = files.filter((file) => /mit/i.test(file));
  const forgotten = join(import.meta.dirname, 'licences', `${name}.txt`);
  const chosen = / OR |\//.test(licence) && mit.length > 0 ? mit : files;
  if (chosen.length > 0) return chosen.map((file) => readFileSync(join(folder, file), 'utf8'));
  if (existsSync(forgotten)) return [readFileSync(forgotten, 'utf8')];
  throw new Error(`${name} has no licence text. Put the one from its project into installer/licences/${name}.txt.`);
}

function crates() {
  const args = 'metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc';
  const command = [...args.split(' '), '--features', 'toneflip-window/release'];
  const metadata = JSON.parse(execFileSync('cargo', command, { cwd: ROOT, encoding: 'utf8', maxBuffer: 2 ** 28 }));
  const packages = new Map(metadata.packages.map((entry) => [entry.id, entry]));
  const links = new Map(metadata.resolve.nodes.map((node) => [node.id, node.deps]));
  const runsOnlyWhileBuilding = ({ targets }) => targets.some(({ kind }) => kind.includes('proc-macro'));
  const found = new Set();
  const visit = (id) => {
    if (found.has(id) || runsOnlyWhileBuilding(packages.get(id))) return;
    found.add(id);
    for (const { pkg, dep_kinds } of links.get(id)) if (dep_kinds.some(({ kind }) => kind === null)) visit(pkg);
  };
  for (const { id, name } of metadata.packages) if (['toneflip', 'toneflip-window'].includes(name)) visit(id);
  return [...found]
    .map((id) => packages.get(id))
    .filter(({ source }) => source)
    .map(({ name, version, license, manifest_path }) => ({
      name,
      version,
      licence: license,
      source: `https://crates.io/crates/${name}/${version}`,
      texts: texts(name, license, dirname(manifest_path)),
    }));
}

function npmPackages() {
  const { packages } = JSON.parse(readFileSync(join(ROOT, 'package-lock.json'), 'utf8'));
  return Object.entries(packages)
    .filter(([path, { dev, devOptional }]) => path && !dev && !devOptional)
    .map(([path, { version, license }]) => {
      const name = path.replace('node_modules/', '');
      const source = `https://www.npmjs.com/package/${name}/v/${version}`;
      return { name, version, licence: license, source, texts: texts(name, license, join(ROOT, path)) };
    });
}

export function libraries() {
  const version = execFileSync('rustc', ['--version'], { cwd: ROOT, encoding: 'utf8' }).split(' ')[1];
  const rust = { name: 'rust', version, licence: 'MIT OR Apache-2.0', source: 'https://github.com/rust-lang/rust' };
  const standard = { ...rust, texts: [readFileSync(join(import.meta.dirname, 'licences', 'rust.txt'), 'utf8')] };
  return [standard, ...npmPackages(), ...crates()];
}
