import { Card } from '../parts/Card';
import css from './ShadowTest.module.css';

export function ShadowTest() {
  return (
    <Card className={css.card}>
      <h2>Shadow test</h2>
      <p>Adjust until you can tell 3 from 2.</p>
      <ol className={css.steps} aria-label="Eight dark greys, from black to the brightest">
        <li>1</li>
        <li>2</li>
        <li>3</li>
        <li>4</li>
        <li>5</li>
        <li>6</li>
        <li>7</li>
        <li>8</li>
      </ol>
    </Card>
  );
}
