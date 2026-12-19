from pathlib import Path

import pytest

import dimensional_config as dc


FIXTURE = Path(__file__).resolve().parents[2] / "rust/tests/fixtures/scenarios/all.conf"
SCENARIOS = {
    "environment": ["prod", "staging", "dev"],
    "cluster": ["us-west-1", "us-east-1", "eu-west-2"],
    "locale": ["en-US", "en-GB", "zh-TW"],
    "tenant": ["client-1", "client-2"],
    "canary": ["normal", "canary-1", "canary-10", "canary-25", "canary-50", "canary-75"],
    "bucket": ["normal", "bucket-1", "bucket-2"],
}


@pytest.mark.parametrize("key,values", SCENARIOS.items())
def test_scenarios(key, values):
    config = dc.load(FIXTURE)
    assert config.selector().get_config().get_string(f"app.{key}") == "default"
    for value in values:
        selected = config.selector().set(key, value).get_config()
        assert selected.get_string(f"app.{key}") == value
        assert selected.get_string("app.retained") == "base"


def test_composition_precedence_and_fallback():
    config = dc.load(FIXTURE)
    selector = config.selector()
    for key, value in zip(SCENARIOS, ["prod", "us-west-1", "en-GB", "client-1", "canary-25", "bucket-2"]):
        selector.set(key, value)
    assert selector.get_config().get_string("app.winner") == "combined"
    assert config.selector().set("environment", "prod").set("cluster", "us-west-1").get_config().get_string("app.winner") == "environment"
    assert config.selector().set("environment", "prod").set("locale", "en-GB").set("tenant", "client-1").get_config().get_string("app.winner") == "locale-tenant"
    selector.set("environment", "typo").set("unknown", "x")
    assert selector.get_config().get_string("app.environment") == "default"
    assert config.selector().get_config().get_string("app.environment") == "default"


def test_types_conversion_and_errors():
    config = dc.loads('''
        text = hello
        count = 42
        ratio = 1.5
        enabled = true
        empty = null
        values = [1, false, {x = "y"}]
        nested { key = value }
        "literal.key" = 123
    ''').selector().get_config()
    assert config.get_string("text") == "hello"
    assert config.get_int("count") == 42
    assert config.get_float("ratio") == 1.5
    assert config.get_bool("enabled") is True
    assert config.get_list("values") == [1, False, {"x": "y"}]
    assert config.get_config("nested").to_dict() == {"key": "value"}
    assert config.to_dict() == {"text": "hello", "count": 42, "ratio": 1.5, "enabled": True, "empty": None, "values": [1, False, {"x": "y"}], "nested": {"key": "value"}, "literal.key": 123}
    assert not config.has("missing")
    with pytest.raises(ValueError):
        config.get_int("missing")
    with pytest.raises(ValueError):
        config.get_bool("nested")
    with pytest.raises(ValueError):
        dc.loads("dimensions { dimension-keys = [")

def test_nested_python_types_and_unicode():
    config = dc.loads('''values = [true, false, null, "你好", [1, 2], {name = "é"}]
        nested { flag = false, text = "雪" }''').selector().get_config()
    assert config.get_list("values") == [True, False, None, "你好", [1, 2], {"name": "é"}]
    assert config.to_dict()["nested"] == {"flag": False, "text": "雪"}


def test_unresolved_selection_and_file_include(tmp_path):
    (tmp_path / "common.conf").write_text("base = hello\n")
    path = tmp_path / "main.conf"
    path.write_text('''include "common.conf"
dimensions { dimension-keys = [env], available-dimensions { env = [prod] } }
result = ${base}
"dimension:env=prod" { base = welcome }
''')
    selected = dc.load(path, unresolved=True).selector().set("env", "prod").get_config()
    assert selected.get_string("result") == "welcome"
    assert selected.to_dict()["result"] == "welcome"
