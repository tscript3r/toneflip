import { useId } from 'react';

/** An area, given as an SVG path, in the colours of the app icon: from a warm lamp to the sky. */
export function LampToSky({ area }: { area: string }) {
  const light = useId();
  return (
    <>
      <linearGradient id={light}>
        <stop offset="0" stopColor="#FF9A3C" />
        <stop offset=".3" stopColor="#FFC78C" />
        <stop offset=".62" stopColor="#FFFFFF" />
        <stop offset="1" stopColor="#B9D0FF" />
      </linearGradient>
      <path d={area} fill={`url(#${light})`} />
    </>
  );
}
