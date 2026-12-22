import { Card } from '../parts/Card';
import type { Tone } from '../tone';
import css from './ToneCurve.module.css';

const BARS = 28;

export function ToneCurve({ tone }: { tone: Tone }) {
  const bars = Array.from({ length: BARS }, (_, i) => tone((i + 0.5) / BARS));
  return (
    <Card className={css.card}>
      <h2>Tone curve</h2>
      <div
        className={css.chart}
        role="img"
        aria-label="Tone curve of this profile, from shadows on the left to highlights on the right"
      >
        {bars.map((bright, i) => {
          const grey = Math.round(255 * bright);
          const style = { height: `${(100 * bright).toFixed(1)}%`, background: `rgb(${grey}, ${grey}, ${grey})` };
          // biome-ignore lint/suspicious/noArrayIndexKey: a bar is its place
          return <div key={i} style={style} />;
        })}
        <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
          <path d="M0 100 L100 0" vectorEffect="non-scaling-stroke" />
        </svg>
      </div>
      <div className={css.legend}>
        <span>Shadows</span>
        <span>Dashed: neutral</span>
        <span>Highlights</span>
      </div>
    </Card>
  );
}
