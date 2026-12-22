import { send } from '../bridge';
import { Card } from '../parts/Card';
import { Choice } from '../parts/Choice';
import { Switch } from '../parts/Switch';
import type { State, Theme } from '../protocol';
import css from './AppSettings.module.css';
import { SettingsRow } from './SettingsRow';

const THEMES: { value: Theme; name: string }[] = [
  { value: 'system', name: 'System' },
  { value: 'dark', name: 'Dark' },
  { value: 'light', name: 'Light' },
];

export function AppSettings({ autostart, news, theme }: Pick<State, 'autostart' | 'news' | 'theme'>) {
  return (
    <Card className={css.card}>
      <h2>App</h2>
      <SettingsRow title="Start with Windows" note="Starts in the tray. No window opens.">
        <Switch label="Start with Windows" on={autostart} onChange={(on) => send({ type: 'autostart', on })} />
      </SettingsRow>
      <SettingsRow
        title="Tell me about new versions"
        note="Asks GitHub when this window opens. You choose when to install."
      >
        <Switch label="Tell me about new versions" on={news} onChange={(on) => send({ type: 'news', on })} />
      </SettingsRow>
      <SettingsRow title="Theme" note="System follows Windows.">
        <Choice
          label="Theme"
          shape="roomy"
          options={THEMES}
          chosen={theme}
          onChoose={(theme) => send({ type: 'theme', theme })}
        />
      </SettingsRow>
    </Card>
  );
}
