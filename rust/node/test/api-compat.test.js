const test = require('node:test');
const assert = require('node:assert/strict');
const { DimensionalConfig } = require('..');

test('selector snapshots, typed getters, objects and errors remain compatible', () => {
  const source = `dimensions {
    dimension-keys = [env]
    available-dimensions { env = [prod] }
  }
  text = base
  count = 42
  ratio = 1.5
  flag = true
  nested { values = [1, 2], nil = null }
  "dimension:env=prod" { text = production, count = 99 }`;
  const config = DimensionalConfig.fromString(source);
  const first = config.selector();
  const second = config.selector();
  const before = first.getConfig();
  first.set('env', 'prod');
  const after = first.getConfig();
  assert.equal(before.getString('text'), 'base');
  assert.equal(after.getString('text'), 'production');
  assert.equal(second.getConfig().getString('text'), 'base');
  assert.equal(after.getI64('count'), 99n);
  assert.equal(after.getF64('ratio'), 1.5);
  assert.equal(after.getBool('flag'), true);
  const object = after.toObject();
  assert.deepEqual(object.nested, { values: [1, 2], nil: null });
  object.nested.values.push(3);
  assert.deepEqual(after.toObject().nested.values, [1, 2]);
  assert.throws(() => after.getI64('missing'), /missing/i);
  assert.throws(() => DimensionalConfig.fromString('{', 'json'));
});

test('i64 boundaries return BigInt and unsafe object numbers throw', () => {
  const config = DimensionalConfig.fromString(
    '{"min":-9223372036854775808,"max":9223372036854775807}', 'json'
  ).selector().getConfig();
  assert.equal(config.getI64('min'), -9223372036854775808n);
  assert.equal(config.getI64('max'), 9223372036854775807n);
  assert.throws(() => config.toObject(), /safe range/);
});
