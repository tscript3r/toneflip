// The shapes of the app icon and the tray icons, as SVG text.

export const APP_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256, 512];
export const TRAY_SIZES = [16, 20, 24, 32, 48];
export const TRAY_STATES = ['desktop', 'game', 'paused', 'problem'];
export const TASKBARS = {
  dark: { ink: '#FFFFFF', alert: '#FFB547' },
  light: { ink: '#1B1B1B', alert: '#A85400' },
};

const lampToSky =
  '<linearGradient id="light" x1="0" y1="0" x2="1" y2="0">' +
  '<stop offset="0" stop-color="#FF9A3C"/><stop offset=".3" stop-color="#FFC78C"/>' +
  '<stop offset=".62" stop-color="#FFFFFF"/><stop offset="1" stop-color="#B9D0FF"/></linearGradient>';

const svg = (size, defs, body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 ${size} ${size}"><defs>${defs}</defs>${body}</svg>`;

/** A tone curve inside a square box, closed along the bottom so that it can be filled. */
function tonePath(kind, start, end) {
  const at = (x, y) => `${+(start + x * (end - start)).toFixed(3)} ${+(start + y * (end - start)).toFixed(3)}`;
  const curve = {
    contrast: `M${at(0, 0.828)} C${at(0.281, 0.828)} ${at(0.375, 0.703)} ${at(0.5, 0.5)} C${at(0.625, 0.297)} ${at(0.719, 0.172)} ${at(1, 0.172)}`,
    lifted: `M${at(0, 0.86)} C${at(0.1, 0.36)} ${at(0.42, 0.14)} ${at(1, 0.08)}`,
  }[kind];
  return `${curve} L${at(1, 1)} L${at(0, 1)} Z`;
}

export function appIcon(size) {
  const small = size < 32;
  const edge = small ? 1 : Math.max(1, size / 64);
  const radius = size * 0.223;
  return svg(
    size,
    `${lampToSky}<clipPath id="tile"><rect width="${size}" height="${size}" rx="${radius}"/></clipPath>`,
    `<g clip-path="url(#tile)"><rect width="${size}" height="${size}" fill="${small ? '#3D3D3D' : '#2B2B2B'}"/>` +
      `<path d="${tonePath('contrast', 0, size)}" fill="url(#light)"/></g>` +
      `<rect x="${edge / 2}" y="${edge / 2}" width="${size - edge}" height="${size - edge}" rx="${radius - edge / 2}" fill="none" stroke="#808080" stroke-opacity=".5" stroke-width="${edge}"/>`,
  );
}

export function trayIcon(size, state, taskbar) {
  const { ink, alert } = TASKBARS[taskbar];
  const line = Math.max(1, Math.round((size / 16) * 1.1));
  const pad = Math.max(1, Math.round(size / 16));
  const mid = pad + line / 2;
  const radius = size * 0.2;
  const frame = `<rect x="${mid}" y="${mid}" width="${size - 2 * mid}" height="${size - 2 * mid}" rx="${radius}" fill="none" stroke="${ink}" stroke-width="${line}"/>`;
  const box = (x, y, width, height, fill) =>
    `<rect x="${x}" y="${y}" width="${width}" height="${height}" fill="${fill}"/>`;

  if (state === 'paused') {
    const bar = Math.round(size / 8);
    const gap = 2 * Math.round(bar / 2);
    const height = 2 * Math.round(size * 0.1875);
    const left = (size - 2 * bar - gap) / 2;
    const top = (size - height) / 2;
    return svg(size, '', frame + box(left, top, bar, height, ink) + box(left + bar + gap, top, bar, height, ink));
  }
  if (state === 'problem') {
    const width = 2 * Math.max(1, Math.floor(size / 16));
    const stem = Math.round(size * 0.28);
    const gap = Math.max(1, Math.round(size / 16));
    const left = (size - width) / 2;
    const top = Math.floor((size - stem - gap - width) / 2);
    return svg(size, '', frame + box(left, top, width, stem, alert) + box(left, top + stem + gap, width, width, alert));
  }
  // The fill runs under the frame, so no gap shows between them.
  const clip = `<clipPath id="in"><rect x="${mid}" y="${mid}" width="${size - 2 * mid}" height="${size - 2 * mid}" rx="${radius}"/></clipPath>`;
  const [kind, fill] = state === 'game' ? ['lifted', 'url(#light)'] : ['contrast', ink];
  return svg(
    size,
    lampToSky + clip,
    `<path d="${tonePath(kind, mid, size - mid)}" fill="${fill}" clip-path="url(#in)"/>${frame}`,
  );
}
