// The page behind "Licences" in the settings.

const safe = (text) => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');

/** One entry per licence text, with all libraries that have exactly this one. */
export function licencePage(libraries) {
  const groups = new Map();
  for (const library of libraries) {
    for (const text of library.texts) {
      const same = text.replace(/\s+/g, ' ').trim();
      const group = groups.get(same) ?? { text: text.trim(), libraries: [] };
      groups.set(same, group);
      group.libraries.push(library);
    }
  }
  const entry = ({ text, libraries }) => {
    const names = libraries.map(({ name, version, source }) => `<a href="${source}">${safe(name)} ${version}</a>`);
    const licences = [...new Set(libraries.map(({ licence }) => licence))];
    return `<details><summary>${libraries.map(({ name }) => safe(name)).join(', ')} <small>${safe(licences.join('; '))}</small></summary><p>${names.join(', ')}</p><pre>${safe(text)}</pre></details>`;
  };
  return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Toneflip: licences</title>
<style>
:root { color-scheme: light dark; font: 16px/1.5 system-ui, sans-serif }
body { max-width: 46rem; margin: 2rem auto; padding: 0 1rem }
summary { padding: .4rem 0; cursor: pointer }
small { opacity: .7 }
pre { white-space: pre-wrap }
</style>
<h1>Licences</h1>
<p>Toneflip has the MIT licence. It contains the work of others: these libraries and fonts.</p>
${[...groups.values()].map(entry).join('\n')}
</html>
`;
}
