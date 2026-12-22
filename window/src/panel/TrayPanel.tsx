import { useEffect } from 'react';
import { close, send } from '../bridge';
import { Button } from '../parts/Button';
import { Card } from '../parts/Card';
import { Curve } from '../parts/Curve';
import { Switch } from '../parts/Switch';
import type { State } from '../protocol';
import { area, toneOf } from '../tone';
import { mainMonitor, viewOf } from '../view';
import { ProfileList } from './ProfileList';
import { panelStatus } from './panelStatus';
import css from './TrayPanel.module.css';

export function TrayPanel({ state }: { state: State }) {
  const { active, automatic, profiles, reason } = state;
  const { title, line, wrong } = panelStatus(state);
  const profile = profiles.find(({ name }) => name === active) ?? profiles[0];

  useEffect(() => {
    const leave = ({ key }: KeyboardEvent) => {
      if (key === 'Escape') close();
    };
    window.addEventListener('keydown', leave);
    return () => window.removeEventListener('keydown', leave);
  }, []);

  return (
    <main className={css.page}>
      <Card className={css.card}>
        <div className={css.heading}>
          <Curve
            area={area(toneOf(viewOf(state, profile, mainMonitor(state))))}
            size="medium"
            lit={reason !== 'paused'}
          />
          <div className={css.words}>
            <h2>{title}</h2>
            <p data-wrong={wrong}>{line}</p>
          </div>
        </div>
        <ProfileList profiles={profiles} active={active} />
        <div className={css.automatic}>
          <Switch
            label="Switch automatically"
            labelled
            on={automatic}
            onChange={(on) => send({ type: 'automatic', on })}
          />
        </div>
        <div className={css.buttons}>
          <Button onClick={() => send({ type: 'open-window' })}>Open Toneflip</Button>
          <Button onClick={() => send({ type: 'quit' })}>Quit</Button>
        </div>
      </Card>
    </main>
  );
}
