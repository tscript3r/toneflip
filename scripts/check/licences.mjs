/** Licences that allow shipping a package with Toneflip. */
const ALLOWED = new Set(['MIT', 'Apache-2.0 OR MIT', 'OFL-1.1']);

/** Packages that end up in the app under a licence that is not on the list. `lock` is a parsed package-lock.json. */
export const unknownLicences = (lock) =>
  Object.entries(lock.packages)
    .filter(([path, entry]) => path && !entry.dev && !entry.devOptional && !ALLOWED.has(entry.license))
    .map(([path, entry]) => `${path.replace('node_modules/', '')}: ${entry.license ?? 'no licence'}`);
