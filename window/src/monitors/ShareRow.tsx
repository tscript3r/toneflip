import { open } from '../bridge';
import { Button } from '../parts/Button';
import type { ModelId } from '../protocol';
import { MonitorRow } from './MonitorRow';

export function ShareRow({ model }: { model: ModelId }) {
  const notes = `Your test is saved as ${model}.toml in the folder monitors. Share it yourself if you want everyone to get full support.`;
  return (
    <MonitorRow title="Add this model for everyone" notes={notes}>
      <Button onClick={() => open('folder')}>Open folder</Button>
    </MonitorRow>
  );
}
