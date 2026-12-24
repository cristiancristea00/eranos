// The loading of the module, in a file of its own, since the runner gives each file a process and the module loads once in
// each.

import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { describe, it } from 'node:test';

import { CurrencyCode, init } from '../src/index.js';

void describe('init', () => {
    // One lost connection that every later call reported again would break the package until the page is loaded anew.
    void it('loads the module after a load that failed, and only once after one that succeeded', async () => {
        await assert.rejects(init(new Uint8Array([0])));

        const loading = init(await readFile(new URL('../src/internal/eranos_web.wasm', import.meta.url)));
        assert.equal(init(new Uint8Array([0])), loading);

        await loading;
        assert.equal(CurrencyCode.of('EUR').code, 'EUR');
    });
});
