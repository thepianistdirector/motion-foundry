# SPDX-License-Identifier: AGPL-3.0-only
"""Check the portable project JSON Schema v1 against the conformance fixtures.

Fixture names state the expected outcome:
  *.valid.json            passes the schema and mf-project validation
  *.schema-invalid.json   rejected by the schema (and by mf-project parsing)
  *.semantic-invalid.json passes the schema; rejected by mf-project validation
                          (crates/mf-project tests check that half)

Needs the `jsonschema` dev dependency (requirements-dev.txt). CI sets
MF_REQUIRE_JSONSCHEMA=1 so a missing package fails instead of skipping.
"""

from __future__ import annotations

import json
import os
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCHEMA_PATH = ROOT / "schemas" / "project.v1.schema.json"
FIXTURES = ROOT / "fixtures" / "projects"

try:
    import jsonschema
except ImportError:  # pragma: no cover - exercised only without the dev dependency
    jsonschema = None

if jsonschema is None and os.environ.get("MF_REQUIRE_JSONSCHEMA") == "1":
    raise ImportError("jsonschema is required: pip install -r requirements-dev.txt")


def fixtures(suffix: str) -> list[Path]:
    return sorted(FIXTURES.glob(f"*{suffix}"))


@unittest.skipIf(jsonschema is None, "pip install -r requirements-dev.txt to run schema tests")
class ProjectSchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
        jsonschema.Draft202012Validator.check_schema(schema)
        cls.validator = jsonschema.Draft202012Validator(schema)

    def errors(self, path: Path) -> list[str]:
        doc = json.loads(path.read_text(encoding="utf-8"))
        return [e.message for e in self.validator.iter_errors(doc)]

    def test_every_fixture_has_a_known_outcome(self) -> None:
        names = [p.name for p in FIXTURES.glob("*.json")]
        known = (".valid.json", ".schema-invalid.json", ".semantic-invalid.json")
        self.assertTrue(names)
        for name in names:
            self.assertTrue(name.endswith(known), name)

    def test_valid_and_semantic_invalid_fixtures_pass_the_schema(self) -> None:
        paths = fixtures(".valid.json") + fixtures(".semantic-invalid.json")
        self.assertGreaterEqual(len(paths), 4)
        for path in paths:
            with self.subTest(fixture=path.name):
                self.assertEqual(self.errors(path), [])

    def test_schema_invalid_fixtures_are_rejected(self) -> None:
        paths = fixtures(".schema-invalid.json")
        self.assertGreaterEqual(len(paths), 3)
        for path in paths:
            with self.subTest(fixture=path.name):
                self.assertNotEqual(self.errors(path), [])

    def test_story_fixture_covers_the_one_minute_story(self) -> None:
        story = json.loads((FIXTURES / "one-minute-story.valid.json").read_text(encoding="utf-8"))
        kinds = [a["kind"] for a in story["assets"]]
        self.assertEqual(kinds.count("video"), 2)
        self.assertEqual(kinds.count("audio"), 1)
        self.assertEqual(len(story["titles"]), 1)
        self.assertEqual([t["kind"] for t in story["transitions"]], ["crossfade"])
        self.assertIn("audio_master", story)
        self.assertTrue(any(c["audio"]["fade_in_ticks"] > 0 for t in story["tracks"] for c in t["clips"]))

    def test_tick_fields_are_integer_typed_and_js_safe(self) -> None:
        schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
        for name in ("ticks", "positive_ticks"):
            self.assertEqual(schema["$defs"][name]["type"], "integer")
            self.assertEqual(schema["$defs"][name]["maximum"], 2**53 - 1)


if __name__ == "__main__":
    unittest.main()
