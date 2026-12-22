import { useEffect } from 'react';
import { isPanel } from './bridge';
import { MainWindow } from './frame/MainWindow';
import { TrayPanel } from './panel/TrayPanel';
import { useAppear } from './useAppear';
import { useTray } from './useTray';

export function App() {
  const state = useTray();
  const panel = isPanel();
  const theme = state?.theme;
  useEffect(() => {
    if (theme) document.documentElement.dataset.theme = theme;
  }, [theme]);
  useAppear(state !== undefined, panel);
  if (!state) return null;
  return panel ? <TrayPanel state={state} /> : <MainWindow state={state} />;
}
