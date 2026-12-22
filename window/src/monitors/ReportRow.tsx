import { useEffect, useRef, useState } from 'react';
import { open, send } from '../bridge';
import { Button } from '../parts/Button';
import type { Monitor } from '../protocol';
import { MonitorRow } from './MonitorRow';

/** Milliseconds after which no report will come any more, because the monitor does not answer. */
const PATIENCE = 30_000;

export function ReportRow({ monitor }: { monitor: Monitor }) {
  const { screen, report } = monitor;
  const [making, setMaking] = useState(false);
  const seen = useRef(report);

  useEffect(() => {
    if (report && report !== seen.current) {
      open('report', report);
      setMaking(false);
    }
    seen.current = report;
  }, [report]);

  useEffect(() => {
    if (!making) return;
    const timer = setTimeout(() => setMaking(false), PATIENCE);
    return () => clearTimeout(timer);
  }, [making]);

  const make = () => {
    send({ type: 'report', screen });
    setMaking(true);
  };
  const notes = (
    <>
      <p>The report lists what the monitor supports. Read it first, then share it yourself.</p>
      {report && <p>Saved as {report}</p>}
    </>
  );
  return (
    <MonitorRow title="Add this model for everyone" notes={notes}>
      <Button disabled={making} onClick={make}>
        {making ? 'Making a report…' : 'Make a report'}
      </Button>
    </MonitorRow>
  );
}
