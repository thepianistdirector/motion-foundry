# SPDX-License-Identifier: AGPL-3.0-only
"""Exercise the base-branch policy reader with offline GitHub responses."""
import json
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / ".github/scripts"))
import check_review_bound as rb  # noqa: E402

POLICY = (ROOT / ".github/review-models.json").read_text()
ASTRA = "gpt-6.3-astra"
LEGACY = "gpt-6.2-astra"
OPUS = "claude-opus-5-5"
NEON = "gemini-4-neon"
HEAD = "a" * 40
BASE = "b" * 40


def review(model, **changes):
    record = dict(head_sha=HEAD, base_sha=BASE, round=1, author_model=NEON,
                  reviewer_model=model, verdict="APPROVE", effort="high")
    record.update(changes)
    return record


class CurrentPolicy(unittest.TestCase):
    def evaluate(self, reviews, author=NEON, extra="", policy=POLICY):
        pr = {"head": {"sha": HEAD}, "base": {"ref": "main", "sha": "c" * 40},
              "body": f"Built-by: {author}\n{extra}"}
        pr["state"] = "open"
        comments = []
        for i, record in enumerate(reviews, 1):
            bound = dict(record, pr_body_sha256=rb.body_hash(pr))
            comments.append(dict(user={"id": 1, "login": "owner"}, id=i, created_at="now", updated_at="now",
                                 body=rb.MARKER + "\n```json\n" + json.dumps(bound) + "\n```"))
        with (
            mock.patch.object(rb, "trusted_target", return_value=({"login": "owner", "id": 1}, "c" * 40)),
            mock.patch.object(rb, "only_open_head", return_value=True),
            mock.patch.object(rb.subprocess, "check_output", return_value=policy) as read,
            mock.patch.object(rb, "gh_request", side_effect=lambda url, _: [] if "/statuses?" in url else pr),
            mock.patch.object(rb, "resolve_merge_base", return_value=BASE),
            mock.patch.object(rb, "list_all_comments", return_value=comments),
            mock.patch.object(rb, "post_status") as post,
        ):
            rb.evaluate_pr("owner/repo", "owner", 1, "")
        self.assertEqual(read.call_args.args[0], ["git", "show", "HEAD:.github/review-models.json"])
        post.assert_called_once()
        self.assertEqual(post.call_args.args[1], HEAD)
        return post.call_args.args[3]

    def test_current_model_and_historical_snapshot(self):
        self.assertEqual(json.loads(POLICY)["models"][ASTRA], "openai")
        self.assertNotIn(LEGACY, json.loads(POLICY)["models"])
        old = POLICY.replace(ASTRA, LEGACY)
        pair = [review(OPUS), review(LEGACY)]
        self.assertEqual(self.evaluate(pair, policy=old), "success")
        self.assertEqual(self.evaluate(pair), "failure")
        self.assertEqual(self.evaluate([review(OPUS), review(ASTRA)], policy=old), "failure")

    def test_exact_revision_author_effort_and_independence(self):
        pair = [review(OPUS), review(ASTRA)]
        self.assertEqual(self.evaluate(pair), "success")
        self.assertEqual(self.evaluate([review(OPUS), review(ASTRA, effort="xhigh")]), "success")
        for bad in ({"head_sha": BASE}, {"base_sha": HEAD}, {"author_model": LEGACY},
                    {"round": 0}, {"reviewer_model": NEON + "-high"},
                    {"reviewer_model": "gpt-6"}, {"effort": None}, {"effort": "medium"}):
            with self.subTest(bad):
                self.assertEqual(self.evaluate([review(OPUS), review(ASTRA, **bad)]), "failure")
        self.assertEqual(self.evaluate(pair + [review(ASTRA, effort="low")]), "failure")
        self.assertEqual(self.evaluate(pair + [review(ASTRA, verdict="CHANGES")]), "failure")

    def test_author_threshold_and_two_independent_families(self):
        pair = [review(model, author_model=ASTRA, author_effort="high") for model in (OPUS, NEON)]
        for effort in ("high", "xhigh"):
            confirmed = [review(model, author_model=ASTRA, author_effort=effort) for model in (OPUS, NEON)]
            self.assertEqual(self.evaluate(confirmed, ASTRA, f"Build-effort: {effort}"), "success")
        for extra in ("", "Build-effort: medium", "Build-effort: high\nBuild-effort: low"):
            self.assertEqual(self.evaluate(pair, ASTRA, extra), "failure")
        same = [pair[0], review(ASTRA, author_model=ASTRA, author_effort="high")]
        self.assertEqual(self.evaluate(same, ASTRA, "Build-effort: high"), "failure")
        for author in (LEGACY, "gpt-6", ASTRA + "-high"):
            self.assertEqual(self.evaluate(pair, author, "Build-effort: high"), "failure")

    def test_rejects_ambiguous_authors_before_selecting_a_family(self):
        for first, second in ((NEON, ASTRA), (ASTRA, NEON), (NEON, NEON), (ASTRA, ASTRA)):
            other = NEON if first == ASTRA else ASTRA
            pair = [review(model, author_model=first, author_effort="high") for model in (OPUS, other)]
            with self.subTest(first=first, second=second):
                self.assertEqual(self.evaluate(pair, first, "Build-effort: high"), "success")
                extra = f"Build-effort: high\nBuilt-by: {second}"
                self.assertEqual(self.evaluate(pair, first, extra), "failure")
        pair = [review(OPUS), review(ASTRA)]
        self.assertEqual(self.evaluate(pair, NEON, f"Built-by: {ASTRA}"), "failure")
        self.assertEqual(self.evaluate(pair, NEON, "Built-by: "), "failure")
