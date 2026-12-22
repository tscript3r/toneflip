import { useEffect, useState } from 'react';
import { newerVersion } from './releases';
import css from './Sidebar.module.css';

/** Leads to the download page if there is a newer version. */
export function NewVersion({ repository, version }: { repository: string; version: string }) {
  const [newer, setNewer] = useState<string>();
  useEffect(() => {
    // Without an answer it says nothing. The next window asks again.
    newerVersion(repository, version).then(setNewer, () => {});
  }, [repository, version]);
  if (!newer) return null;
  return (
    <a className={css.link} href={`${repository}/releases/latest`} target="_blank" rel="noreferrer">
      <svg width="20" height="20" viewBox="0 0 20 20" aria-hidden="true">
        <path d="M10 3 V12.5 M6 8.5 L10 12.5 L14 8.5 M4 16.5 H16" />
      </svg>
      Version {newer} is out
    </a>
  );
}
