import { close, maximise, minimise } from '../bridge';
import { LampToSky } from '../parts/LampToSky';
import css from './TitleBar.module.css';

export function TitleBar() {
  return (
    <header className={css.bar} data-tauri-drag-region="deep">
      <svg className={css.logo} width="20" height="20" viewBox="0 0 64 64" aria-hidden="true">
        <LampToSky area="M0 53 C18 53 24 45 32 32 C40 19 46 11 64 11 V64 H0 Z" />
      </svg>
      <span className={css.name}>Toneflip</span>
      <button type="button" className={css.button} aria-label="Minimise" onClick={minimise}>
        <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
          <path d="M1 6 H11" />
        </svg>
      </button>
      <button type="button" className={css.button} aria-label="Maximise" onClick={maximise}>
        <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
          <rect x="1.5" y="1.5" width="9" height="9" rx="1.5" />
        </svg>
      </button>
      <button type="button" className={css.button} aria-label="Close to tray" onClick={close}>
        <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
          <path d="M1.5 1.5 L10.5 10.5 M10.5 1.5 L1.5 10.5" />
        </svg>
      </button>
    </header>
  );
}
