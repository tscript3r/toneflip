import { send } from '../bridge';
import { Button } from '../parts/Button';
import type { Monitor } from '../protocol';
import { useWaiting } from '../useWaiting';
import css from './ConnectionRow.module.css';
import { MonitorRow } from './MonitorRow';

/** Milliseconds: long enough to be read. */
const SHORTEST = 500;
const LONGEST = 2000;

export function ConnectionRow({ monitor }: { monitor: Monitor }) {
  const [testing, wait] = useWaiting(monitor, SHORTEST, LONGEST);
  const { screen, answers, time } = monitor;
  const test = () => {
    send({ type: 'time', screen });
    wait();
  };
  return (
    <MonitorRow title="Connection">
      <span className={css.result} role="status">
        {testing ? 'Testing…' : answers && time !== null ? `Answers in about ${round(time)} ms` : 'Does not answer'}
      </span>
      <Button onClick={test}>Test</Button>
    </MonitorRow>
  );
}

const round = (time: number) => Math.max(10, 10 * Math.round(time / 10));
