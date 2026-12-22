import { useId } from 'react';
import { send } from '../bridge';
import { Button } from '../parts/Button';
import type { ProfileId } from '../protocol';
import { takeFocus } from '../takeFocus';

interface Props {
  profile: ProfileId;
  onRemoved: () => void;
  onKeep: () => void;
}

/** Asks before a profile is removed, because nothing brings its settings back. */
export function RemoveQuestion({ profile, onRemoved, onKeep }: Props) {
  const question = useId();
  const remove = () => {
    send({ type: 'remove', profile });
    onRemoved();
  };
  return (
    <>
      <span id={question}>Remove {profile} and its settings?</span>
      <Button onClick={remove}>Remove</Button>
      <Button ref={takeFocus} aria-describedby={question} onClick={onKeep}>
        Keep
      </Button>
    </>
  );
}
