import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { act, render, screen } from '@testing-library/react';
import { expect, onTestFinished, test, vi } from 'vitest';
import { DESKTOP } from '../protocol';
import { sample } from '../test/sample';
import { NewVersion } from './NewVersion';
import { newerVersion } from './releases';
import { Sidebar } from './Sidebar';

vi.mock('../repository', () => ({ REPOSITORY: 'https://github.com/someone/toneflip' }));

/** A server that answers like GitHub, and writes down what it was asked. */
async function fakeGitHub(status: number, body: object) {
  const asked: (string | undefined)[] = [];
  const server = createServer(({ url }, answer) => {
    asked.push(url);
    answer.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify(body));
  });
  await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
  onTestFinished(() => {
    server.closeAllConnections();
    server.close();
  });
  return { asked, repository: `http://127.0.0.1:${(server.address() as AddressInfo).port}/toneflip` };
}

test('tells about a newer version and leads to its page', async () => {
  const { asked, repository } = await fakeGitHub(200, { tag_name: 'v1.10.0' });
  render(<NewVersion repository={repository} version="1.9.0" />);
  const link = await screen.findByRole('link', { name: 'Version 1.10.0 is out' });
  expect(link.getAttribute('href')).toBe(`${repository}/releases/latest`);
  expect(asked).toEqual(['/toneflip/releases/latest']);
});

test.each([
  ['the same version', 200, { tag_name: 'v1.0.0' }],
  ['an older version', 200, { tag_name: '0.9.9' }],
  ['something else', 200, { tag_name: 'nightly' }],
  ['that there is no release', 404, { message: 'Not Found' }],
])('says nothing when GitHub answers with %s', async (_, status, body) => {
  const { repository } = await fakeGitHub(status, body);
  expect(await newerVersion(repository, '1.0.0')).toBeUndefined();
});

test.each([
  ['asks GitHub', true, [['https://api.github.com/repos/someone/toneflip/releases/latest']]],
  ['asks nobody when the setting is off', false, []],
])('%s', async (_, news, calls) => {
  const fetch = vi.fn().mockRejectedValue(new TypeError('offline'));
  vi.stubGlobal('fetch', fetch);
  onTestFinished(() => void vi.unstubAllGlobals());
  render(
    <Sidebar state={sample({ news })} page="profile" open={DESKTOP} onOpenProfile={vi.fn()} onOpenPage={vi.fn()} />,
  );
  await act(async () => {});
  expect(fetch.mock.calls).toEqual(calls);
  expect(screen.queryByRole('link')).toBeNull();
});

test('asks nobody while the repository is not public', async () => {
  expect(await newerVersion('', '1.0.0')).toBeUndefined();
});
