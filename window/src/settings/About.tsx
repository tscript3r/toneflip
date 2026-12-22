import { open } from '../bridge';
import { Button } from '../parts/Button';
import { Card } from '../parts/Card';
import css from './About.module.css';

export function About({ version, repository }: { version: string; repository: string }) {
  return (
    <Card className={css.card}>
      <div className={css.words}>
        <h2>Toneflip {version}</h2>
        <p>Free and open source</p>
      </div>
      {repository && (
        <a className={css.link} href={repository} target="_blank" rel="noreferrer">
          Source code
        </a>
      )}
      <Button kind="text" onClick={() => open('licences')}>
        Licences
      </Button>
    </Card>
  );
}
