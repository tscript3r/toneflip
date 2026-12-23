import { send } from '../bridge';
import { Button } from '../parts/Button';
import type { Monitor, Test } from '../protocol';
import { ModeNames } from './ModeNames';
import { MonitorRow } from './MonitorRow';
import css from './TestRow.module.css';

const FAILED: Record<Extract<Test, { step: 'failed' }>['why'], string> = {
  busy: 'Close your games and turn HDR off first. Then try again.',
  interrupted: 'The test stopped because a game started or the monitors changed. Everything is back as it was.',
  'no-answer':
    'The monitor stopped answering, so some settings may not be back. Check the picture in its own menu, then try again.',
};

interface Props {
  monitor: Monitor;
  /** Whether a test runs on any monitor. Only one can. */
  testing: boolean;
}

export function TestRow({ monitor: { screen, test }, testing }: Props) {
  if (test?.step === 'naming') return <ModeNames modes={test.modes} />;

  const isOn = test?.step === 'running' || test?.step === 'stopping';
  const notes = (
    <>
      {/* Always there, because screen readers only announce changes. */}
      <p className={css.status} role="status">
        {test?.step === 'stopping' && 'Putting everything back…'}
        {test?.step === 'failed' && FAILED[test.why]}
      </p>
      {test?.step === 'running' && (
        <progress className={css.progress} aria-label="Progress of the test" value={test.done} max={test.total} />
      )}
      {!test && (
        <>
          <p>
            Toneflip tries every setting in every picture mode and puts it back. This takes about two minutes, and the
            picture changes all the time.
          </p>
          <p>Then this model has full support on this PC. Don’t use the monitor’s own buttons until it is done.</p>
        </>
      )}
    </>
  );
  return (
    <MonitorRow title={isOn ? 'Testing this model' : 'Test this model'} notes={notes}>
      {/* Both are in the same place, so that the button that was pressed keeps the focus. */}
      {test?.step === 'running' ? (
        <Button onClick={() => send({ type: 'stop-test' })}>Cancel</Button>
      ) : (
        !isOn && (
          <Button disabled={testing} onClick={() => send({ type: 'test', screen })}>
            Test my monitor
          </Button>
        )
      )}
    </MonitorRow>
  );
}
