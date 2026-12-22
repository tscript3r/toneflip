import { Card } from '../parts/Card';
import css from './ColourTest.module.css';

export function ColourTest() {
  return (
    <Card className={css.card}>
      <h2>Colour test</h2>
      <p>Skin, sky and leaves should look natural.</p>
      <div className={css.colours} role="img" aria-label="Eight reference colours">
        <div />
        <div />
        <div />
        <div />
        <div />
        <div />
        <div />
        <div />
      </div>
    </Card>
  );
}
