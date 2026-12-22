import { invoke } from '@tauri-apps/api/core';
import { useEffect } from 'react';

export function App() {
  useEffect(() => {
    // Two frames later the first picture is on the screen.
    requestAnimationFrame(() => requestAnimationFrame(() => invoke('send', { message: '{"type":"ready"}' })));
  }, []);
  return <h1>Toneflip</h1>;
}
