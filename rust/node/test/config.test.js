const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const { DimensionalConfig } = require('..');

const fixture = path.join(__dirname, '../../tests/fixtures/scenarios/all.conf');
const scenarios = {
  environment: ['prod', 'staging', 'dev'], cluster: ['us-west-1', 'us-east-1', 'eu-west-2'],
  locale: ['en-US', 'en-GB', 'zh-TW'], tenant: ['client-1', 'client-2'],
  canary: ['normal', 'canary-1', 'canary-10', 'canary-25', 'canary-50', 'canary-75'],
  bucket: ['normal', 'bucket-1', 'bucket-2'],
};
test('six conformance dimensions, unknown values and reusable selectors', () => {
  const config = DimensionalConfig.fromFile(fixture);
  for (const [key, values] of Object.entries(scenarios)) {
    const selector = config.selector();
    assert.equal(selector.getConfig().getString(`app.${key}`), 'default');
    for (const value of values) {
      selector.set(key, value);
      assert.equal(selector.getConfig().getString(`app.${key}`), value);
      assert.equal(selector.getConfig().getString('app.retained'), 'base');
    }
    selector.set(key, 'unknown');
    selector.set('unknown-dimension', 'anything');
    assert.equal(selector.getConfig().getString(`app.${key}`), 'default');
  }
});
test('composition and precedence', () => {
  const config = DimensionalConfig.fromFile(fixture);
  const selector = config.selector();
  for (const [k, v] of Object.entries({ environment: 'prod', cluster: 'us-west-1', locale: 'en-GB', tenant: 'client-1', canary: 'canary-25', bucket: 'bucket-2' })) selector.set(k, v);
  assert.equal(selector.getConfig().getString('app.winner'), 'combined');
  const other = config.selector();
  other.set('environment', 'prod'); other.set('cluster', 'us-west-1');
  assert.equal(other.getConfig().getString('app.winner'), 'environment');
  assert.equal(config.selector().getConfig().getString('app.winner'), 'base');
});
test('equal-rank conflicts retain both non-conflicting leaves', () => {
  const config = DimensionalConfig.fromString(`dimensions { dimension-keys = [a,b,c,d,e,f], available-dimensions { a=[x], b=[x], c=[x], d=[x], e=[x], f=[x] } }
  winner=base
  "dimension:a=x;f=x" { winner=af, only_af=yes }
  "dimension:b=x;e=x" { winner=be, only_be=yes }`);
  const s = config.selector(); for (const key of ['a','b','e','f']) s.set(key, 'x');
  const result = s.getConfig();
  assert.ok(['af', 'be'].includes(result.getString('winner')));
  assert.equal(result.getBool('only_af'), true); assert.equal(result.getBool('only_be'), true);
});
test('formats, conversion, typed access and errors', () => {
  const inputs = [
    ['hocon', 'name=hello\nnum=42\nfloat=1.5\nflag=true\nnested { list=[1,2], nil=null }'],
    ['json', '{"name":"hello","num":42,"float":1.5,"flag":true,"nested":{"list":[1,2],"nil":null}}'],
    ['toml', 'name="hello"\nnum=42\nfloat=1.5\nflag=true\n[nested]\nlist=[1,2]'],
    ['yaml', 'name: hello\nnum: 42\nfloat: 1.5\nflag: true\nnested:\n  list: [1, 2]\n  nil: null'],
  ];
  for (const [format, input] of inputs) {
    const selected = DimensionalConfig.fromString(input, format).selector().getConfig();
    assert.equal(selected.getString('name'), 'hello');
    assert.equal(selected.getI64('num'), 42n);
    assert.equal(selected.getF64('float'), 1.5);
    assert.equal(selected.getBool('flag'), true);
    const object = selected.toObject();
    assert.deepEqual(object.nested.list, [1,2]);
    assert.throws(() => selected.getI64('missing'));
  }
  assert.throws(() => DimensionalConfig.fromString('{}', 'invalid'));
  assert.throws(() => DimensionalConfig.fromFile('/missing/config'));
  const huge = DimensionalConfig.fromString('{"n":9223372036854775807}', 'json').selector().getConfig();
  assert.equal(huge.getI64('n'), 9223372036854775807n);
  assert.throws(() => huge.toObject(), /safe range/);
});
