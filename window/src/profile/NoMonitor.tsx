import { Button } from '../parts/Button';
import { Card } from '../parts/Card';
import css from './NoMonitor.module.css';

export function NoMonitor({ onOpenMonitors }: { onOpenMonitors: () => void }) {
  return (
    <Card className={css.card}>
      <h2>Monitor</h2>
      <p>Allow a monitor first. Then this profile can have its own picture on it.</p>
      <Button kind="text" onClick={onOpenMonitors}>
        Open Monitors
      </Button>
    </Card>
  );
}
