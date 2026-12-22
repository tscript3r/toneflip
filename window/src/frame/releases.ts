/** The newest release, if it is newer than `version`. */
export async function newerVersion(repository: string, version: string): Promise<string | undefined> {
  if (!repository) return;
  // GitHub's API has a repository's pages under another address.
  const api = repository.replace('https://github.com/', 'https://api.github.com/repos/');
  const answer = await fetch(`${api}/releases/latest`);
  const { tag_name } = await answer.json();
  const newest = /^v?(\d+\.\d+\.\d+)$/.exec(tag_name)?.[1];
  return newest && newest.localeCompare(version, 'en', { numeric: true }) > 0 ? newest : undefined;
}
