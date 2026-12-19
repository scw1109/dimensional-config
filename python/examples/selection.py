from pathlib import Path

import dimensional_config

fixture = Path(__file__).resolve().parents[2] / "rust/tests/fixtures/scenarios/all.conf"
config = dimensional_config.load(fixture)
selected = config.selector().set("environment", "prod").set("cluster", "us-west-1").get_config()
print(selected.get_string("app.winner"))
print(selected.to_dict()["app"])
