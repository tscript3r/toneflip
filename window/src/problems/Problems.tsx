import { Button } from '../parts/Button';
import { Card } from '../parts/Card';
import { WarningSign } from '../parts/WarningSign';
import type { Problem } from '../protocol';
import { explain } from './explain';
import css from './Problems.module.css';

interface Props {
  problems: Problem[];
  /** At the top of a page, or inside a column that has its own edges. */
  place: 'page' | 'column';
}

export function Problems({ problems, place }: Props) {
  if (problems.length === 0) return null;
  // Two equal monitors can have the same problem. One card says it for both.
  const different = new Map(problems.map((problem) => [JSON.stringify(problem), problem]));
  return (
    <div className={`${css.problems} ${css[place]}`}>
      {[...different].map(([key, problem]) => {
        const { title, text, button, act } = explain(problem);
        return (
          <Card key={key} className={css.problem}>
            <WarningSign size={26} />
            <div className={css.words}>
              <h2>{title}</h2>
              <p>{text}</p>
            </div>
            <Button onClick={act}>{button}</Button>
          </Card>
        );
      })}
    </div>
  );
}
