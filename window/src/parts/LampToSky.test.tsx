import { render } from '@testing-library/react';
import { expect, test } from 'vitest';
import icon from '../../../assets/icons/app/icon.svg?raw';
import { LampToSky } from './LampToSky';

const colours = (picture: ParentNode) =>
  [...picture.querySelectorAll('stop')].map((stop) => [stop.getAttribute('offset'), stop.getAttribute('stop-color')]);

test('has exactly the colours of the app icon', () => {
  const { container } = render(
    <svg aria-hidden="true">
      <LampToSky area="M0 0 H36 V36 Z" />
      <LampToSky area="M0 0 H9 V9 Z" />
    </svg>,
  );
  const wanted = colours(new DOMParser().parseFromString(icon, 'image/svg+xml'));
  expect(wanted).toHaveLength(4);
  const paths = [...container.querySelectorAll('path')];
  expect(paths.map((path) => path.getAttribute('d'))).toEqual(['M0 0 H36 V36 Z', 'M0 0 H9 V9 Z']);
  const gradients = paths.map((path) => path.getAttribute('fill')?.match(/^url\(#(.+)\)$/)?.[1] ?? '');
  expect(new Set(gradients).size).toBe(2);
  for (const id of gradients) expect(colours(document.getElementById(id) as HTMLElement)).toEqual(wanted);
});
