import json
from pathlib import Path
import tempfile
import unittest

from coverage_site import generate


class CoverageSiteTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        self.sha = "a" * 40
        self.data = {"data": [{"totals": {
            "lines": {"count": 400, "covered": 357, "percent": 100},
            "regions": {"count": 200, "covered": 171},
        }}]}

    def generate(self):
        generate(self.data, self.directory, self.sha, "owner/repo", "123")

    def test_badge_uses_counts_and_provenance(self):
        self.generate()
        badge = json.loads((self.directory / "badge.json").read_text())
        self.assertEqual(badge["message"], "89.25%")
        self.assertEqual(badge["schemaVersion"], 1)
        self.assertEqual(badge["color"], "brightgreen")
        page = (self.directory / "index.html").read_text()
        self.assertIn(self.sha, page)
        self.assertIn("https://github.com/owner/repo/actions/runs/123", page)
        self.assertIn("85.50%", page)
        self.assertIn("html/index.html", page)

    def test_invalid_counts_are_rejected(self):
        for count, covered in [(0, 0), (2, 3), (2, -1), (True, 1)]:
            with self.subTest(count=count, covered=covered):
                self.data["data"][0]["totals"]["lines"] = {
                    "count": count, "covered": covered
                }
                with self.assertRaises(ValueError):
                    self.generate()
                self.assertFalse((self.directory / "badge.json").exists())

    def test_color_tracks_expanded_scope_line_floor(self):
        self.data["data"][0]["totals"]["lines"] = {"count": 100, "covered": 74}
        self.generate()
        self.assertEqual(json.loads((self.directory / "badge.json").read_text())["color"], "green")
        self.data["data"][0]["totals"]["lines"]["covered"] = 73
        self.generate()
        self.assertEqual(json.loads((self.directory / "badge.json").read_text())["color"], "red")

    def test_invalid_provenance_is_rejected(self):
        for sha, repository, run_id in [
            ("bad", "owner/repo", "123"),
            (self.sha, 'owner/repo"><script>', "123"),
            (self.sha, "owner/repo", "../123"),
        ]:
            with self.subTest(sha=sha, repository=repository, run_id=run_id):
                with self.assertRaises(ValueError):
                    generate(self.data, self.directory, sha, repository, run_id)
                self.assertFalse((self.directory / "badge.json").exists())


if __name__ == "__main__":
    unittest.main()
