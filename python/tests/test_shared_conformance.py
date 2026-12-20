import json
from pathlib import Path

import pytest

import dimensional_config as dc

ROOT = Path(__file__).resolve().parents[2] / "tests" / "conformance"
CASES = json.loads((ROOT / "cases.json").read_text())
UNSUPPORTED = {"json-combined", "toml-combined", "yaml-combined"}


def test_expected_skips_are_exact():
    assert len(CASES) == 10
    assert len({case["id"] for case in CASES}) == len(CASES)
    assert {case["id"] for case in CASES if case["format"] != "hocon"} == UNSUPPORTED


@pytest.mark.parametrize("case", CASES, ids=lambda case: case["id"])
def test_shared_conformance(case):
    if case["id"] in UNSUPPORTED:
        pytest.skip("Python public API only loads HOCON")
    assert case["format"] == "hocon", "unexpected unsupported format"

    def select():
        config = dc.load(ROOT / case["fixture"])
        selector = config.selector()
        for key, value in case["selector"].items():
            selector.set(key, value)
        return selector.get_config()

    if "error_contains" in case:
        with pytest.raises(ValueError) as error:
            select()
        assert any(text.lower() in str(error.value).lower() for text in case["error_contains"])
        return
    selected = select()
    actual = selected.to_dict()
    assert actual == case["expected"] if "expected" in case else actual in case["expected_any"]
    if case["id"] == "typed-getters":
        expected = case["expected"]
        assert selected.get_string("text") == expected["text"]
        assert selected.get_int("count") == expected["count"]
        assert selected.get_float("ratio") == expected["ratio"]
        assert selected.get_bool("enabled") == expected["enabled"]
    if "getter_error" in case:
        check = case["getter_error"]
        with pytest.raises(ValueError) as error:
            selected.get_int(check["path"])
        assert check["contains"] in str(error.value)
