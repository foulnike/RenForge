import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { blockStatus, diagnose, fixFile, stripLeadingPrefix } from '../src/diagnostics.js';

const cases = JSON.parse(readFileSync(new URL('./interpolation-cases.json', import.meta.url), 'utf8'));

for (const { name, original, translation, accepted } of cases) {
  test(name, () => {
    const block = { original, translation, block_type: 'menu' };
    assert.equal(blockStatus(block), accepted ? 'translated' : 'error');
    if (accepted) {
      assert.deepEqual(diagnose(block), []);
      assert.equal(stripLeadingPrefix(translation, original), null);
      assert.equal(fixFile([block]), 0);
    }
  });
}
