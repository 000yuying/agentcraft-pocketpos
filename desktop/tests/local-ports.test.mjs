import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';
import { localConfig, defaults, serviceEnvironment, tauriConfig } from '../../scripts/local-config.mjs';

test('未設定、環境檔及環境變數優先順序與衍生網址', () => {
  const folder = mkdtempSync(`${tmpdir()}/pos-ports-`);
  const directory = pathToFileURL(`${folder}/`);
  try {
    const config = localConfig({}, directory);
    assert.equal(config.APP_PORT, defaults.APP_PORT);
    assert.equal(config.API_PORT, defaults.API_PORT);
    assert.equal(config.appOrigin, `http://127.0.0.1:${defaults.APP_PORT}`);
    assert.equal(config.apiOrigin, `http://127.0.0.1:${defaults.API_PORT}`);
    writeFileSync(new URL('.env', directory), 'APP_PORT=19320\nAPI_PORT=19321\n');
    assert.equal(localConfig({}, directory).APP_PORT, 19320);
    const custom = localConfig({ APP_PORT: '19420', API_PORT: '19421' }, directory);
    assert.equal(custom.appOrigin, 'http://127.0.0.1:19420');
    assert.equal(custom.apiOrigin, 'http://127.0.0.1:19421');
    assert.equal(serviceEnvironment(custom).APP_URL, custom.apiOrigin);
    assert.equal(tauriConfig(custom).build.devUrl, custom.appOrigin);
    for (const APP_PORT of ['0', '65536', 'abc', '1.5', '']) assert.throws(() => localConfig({ APP_PORT }, directory));
    assert.throws(() => localConfig({ APP_PORT: '19321' }, directory));
  } finally { rmSync(folder, { recursive: true }); }
});

test('Vite 使用自訂埠、代理及 strictPort', async () => {
  const { spawnSync } = await import('node:child_process');
  const result = spawnSync(process.execPath, ['--input-type=module', '-e', `
    import assert from 'node:assert/strict';
    import { resolveConfig } from 'vite';
    const c = await resolveConfig({}, 'serve');
    assert.equal(c.server.port, 19420);
    assert.equal(c.preview.port, 19420);
    assert.equal(c.server.strictPort, true);
    assert.equal(c.preview.strictPort, true);
    for (const target of Object.values(c.server.proxy)) assert.equal(target, 'http://127.0.0.1:19421');
  `], { cwd: new URL('../', import.meta.url), env: { ...process.env, APP_PORT: '19420', API_PORT: '19421' }, encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr);
});
