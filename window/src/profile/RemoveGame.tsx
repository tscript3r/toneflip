import { useId, useState } from 'react';
import { send } from '../bridge';
import { Button } from '../parts/Button';
import type { ProfileId } from '../protocol';
import css from './RemoveGame.module.css';

/** For buttons that take the place of the one that was pressed. */
const takeFocus = (button: HTMLButtonElement | null) => button?.focus();

export function RemoveGame({ game, onRemoved }: { game: ProfileId; onRemoved: () => void }) {
  const [asking, setAsking] = useState<boolean>();
  const question = useId();
  const remove = () => {
    send({ type: 'remove', profile: game });
    onRemoved();
  };
  return (
    <div className={css.remove}>
      {asking ? (
        <>
          <span id={question}>Remove {game} and its settings?</span>
          <Button onClick={remove}>Remove</Button>
          <Button ref={takeFocus} aria-describedby={question} onClick={() => setAsking(false)}>
            Keep
          </Button>
        </>
      ) : (
        <Button kind="text" ref={asking === false ? takeFocus : undefined} onClick={() => setAsking(true)}>
          Remove this profile
        </Button>
      )}
    </div>
  );
}
