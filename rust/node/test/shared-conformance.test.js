const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const fs = require('node:fs');
const { DimensionalConfig } = require('..');

const root = path.resolve(__dirname, '../../../tests/conformance');
const cases = JSON.parse(fs.readFileSync(path.join(root, 'cases.json'), 'utf8'));

test('shared conformance corpus: zero skipped cases', async t => {
  assert.equal(cases.length, 10);
  assert.equal(new Set(cases.map(c => c.id)).size, cases.length);
  for (const c of cases) {
    await t.test(c.id, () => {
      const select = () => {
        const config = DimensionalConfig.fromFile(path.join(root, c.fixture), c.format);
        const selector = config.selector();
        for (const [key, value] of Object.entries(c.selector)) selector.set(key, value);
        return selector.getConfig();
      };
      if (c.error_contains) {
        assert.throws(select, error => c.error_contains.some(text =>
          error.message.toLowerCase().includes(text.toLowerCase())));
        return;
      }
      const result = select();
      const actual = result.toObject();
      if (c.expected) assert.deepEqual(actual, c.expected);
      else assert.ok(c.expected_any.some(value => {
        try { assert.deepEqual(actual, value); return true; } catch { return false; }
      }), JSON.stringify(actual));
      if (c.id === 'typed-getters') {
        assert.equal(result.getString('text'), c.expected.text);
        assert.equal(result.getI64('count'), BigInt(c.expected.count));
        assert.equal(result.getF64('ratio'), c.expected.ratio);
        assert.equal(result.getBool('enabled'), c.expected.enabled);
      }
      if (c.getter_error) {
        assert.throws(() => result.getI64(c.getter_error.path),
          error => error.message.includes(c.getter_error.contains));
      }
    });
  }
});
