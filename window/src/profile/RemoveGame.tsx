import { useState } from 'react';
import { Button } from '../parts/Button';
import type { ProfileId } from '../protocol';
import { takeFocus } from '../takeFocus';
import css from './RemoveGame.module.css';
import { RemoveQuestion } from './RemoveQuestion';

export function RemoveGame({ game, onRemoved }: { game: ProfileId; onRemoved: () => void }) {
  const [asking, setAsking] = useState<boolean>();
  return (
    <div className={css.remove}>
      {asking ? (
        <RemoveQuestion profile={game} onRemoved={onRemoved} onKeep={() => setAsking(false)} />
      ) : (
        <Button kind="text" ref={asking === false ? takeFocus : undefined} onClick={() => setAsking(true)}>
          Remove this profile
        </Button>
      )}
    </div>
  );
}
