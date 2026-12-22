import { Card } from '../parts/Card';
import css from './Promises.module.css';

export function Promises() {
  return (
    <Card className={css.card}>
      <h2>What Toneflip touches</h2>
      <h3>It changes</h3>
      <ul>
        <li>The monitor’s own settings, over the display cable</li>
        <li>NVIDIA vibrance, hue and gamma, only in profiles where you turn them on</li>
      </ul>
      <h3>It reads</h3>
      <ul>
        <li>Which program is in front and on which monitor, twice a second</li>
        <li>The names of running programs, to find the ones you added</li>
      </ul>
      <h3>It never</h3>
      <ul>
        <li>Opens a game or reads its memory</li>
        <li>Draws anything over a game</li>
        <li>Presses keys or moves the mouse</li>
        <li>Changes game files</li>
      </ul>
      <div className={css.games}>
        <h3>Games with anti-cheat</h3>
        <p>
          No game maker has reviewed Toneflip. For these games, use only the monitor settings and leave the graphics
          card part off.
        </p>
      </div>
    </Card>
  );
}
