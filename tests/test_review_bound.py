import json
import os
import sys
import unittest
import urllib.error
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / ".github/scripts"))
import check_review_bound as rb  # noqa: E402

BASE_SHA = "1" * 40
MERGE_BASE_SHA = "2" * 40
STALE_BASE_SHA = "3" * 40
HEAD_SHA = "a" * 40
ALLOWLIST = {
    "claude-opus-5-5": "anthropic",
    "gpt-6.2-astra": "openai",
    "gemini-4-neon": "google",
}


def make_comment(reviewer_model: str, base_sha: str, verdict: str = "APPROVE", login: str = "owner") -> dict:
    rec = {
        "head_sha": HEAD_SHA,
        "base_sha": base_sha,
        "author_model": "gemini-4-neon",
        "pr_body_sha256": rb.body_hash({"body": "Built-by: gemini-4-neon"}),
        "reviewer_model": reviewer_model,
        "effort": "high" if reviewer_model == "claude-opus-5-5" else "medium",
        "round": 1,
        "verdict": verdict,
        "fixed": 0,
        "declined": 0,
        "reviewer_link": "t3-thread://example",
    }
    return {
        "user": {"login": login, "id": 1}, "created_at": "now", "updated_at": "now",
        "body": f"<!-- review-bound v1 -->\n```json\n{json.dumps(rec)}\n```\n",
    }


def fake_env() -> dict[str, str]:
    return {
        "GITHUB_TOKEN": "test-token",
        "GITHUB_REPOSITORY": "owner/repo",
        "PR_NUMBER": "2",
    }


class TestCheckReviewBound(unittest.TestCase):
    def _run_eval(self, pr: dict, comments: list[dict], merge_base: str = MERGE_BASE_SHA) -> list[dict]:
        pr.setdefault("state", "open")
        for i, item in enumerate(comments, 1):
            item["id"] = i
        posted: list[dict] = []

        def fake_gh(url: str, token: str, method: str = "GET", payload: dict | None = None):
            if url.endswith("/pulls/2"):
                return pr
            if "/statuses?" in url:
                return []
            if "/compare/" in url:
                return {"merge_base_commit": {"sha": merge_base}}
            if "/issues/2/comments" in url:
                return comments
            if f"/statuses/{HEAD_SHA}" in url and method == "POST":
                assert payload is not None
                posted.append(payload)
                return {"state": payload["state"]}
            raise AssertionError(f"Unexpected request: {method} {url}")

        with (
            mock.patch.dict(os.environ, fake_env(), clear=False),
            mock.patch.object(rb, "load_policy", return_value={"models": ALLOWLIST}),
            mock.patch.object(rb, "trusted_target", return_value=({"login": "owner", "id": 1}, BASE_SHA)),
            mock.patch.object(rb, "only_open_head", return_value=True),
            mock.patch.object(rb, "gh_request", side_effect=fake_gh),
        ):
            rc = rb.evaluate()
        self.assertEqual(rc, 0)
        return posted

    def test_retargeted_pr_with_stale_base_sha_fails(self) -> None:
        pr = {
            "head": {"sha": HEAD_SHA, "repo": {"full_name": "owner/repo"}},
            "base": {"ref": "main", "sha": BASE_SHA},
            "body": "Built-by: gemini-4-neon\n",
        }
        comments = [
            make_comment("claude-opus-5-5", STALE_BASE_SHA),
            make_comment("gpt-6.2-astra", STALE_BASE_SHA),
        ]
        posted = self._run_eval(pr, comments, merge_base=MERGE_BASE_SHA)
        self.assertEqual(len(posted), 1)
        self.assertEqual(posted[0]["state"], "failure")

    def test_fork_pr_is_evaluated_and_can_pass(self) -> None:
        pr = {
            "head": {"sha": HEAD_SHA, "repo": {"full_name": "contributor/repo"}},
            "base": {"ref": "main", "sha": BASE_SHA},
            "body": "Built-by: gemini-4-neon\n",
        }
        comments = [
            make_comment("claude-opus-5-5", MERGE_BASE_SHA),
            make_comment("gpt-6.2-astra", MERGE_BASE_SHA),
        ]
        posted = self._run_eval(pr, comments, merge_base=MERGE_BASE_SHA)
        self.assertEqual(len(posted), 1)
        self.assertEqual(posted[0]["state"], "success")

    def test_later_changes_revokes_prior_approve(self) -> None:
        pr = {
            "head": {"sha": HEAD_SHA, "repo": {"full_name": "owner/repo"}},
            "base": {"ref": "main", "sha": BASE_SHA},
            "body": "Built-by: gemini-4-neon\n",
        }
        comments = [
            make_comment("claude-opus-5-5", MERGE_BASE_SHA, "APPROVE"),
            make_comment("gpt-6.2-astra", MERGE_BASE_SHA, "APPROVE"),
            make_comment("gpt-6.2-astra", MERGE_BASE_SHA, "CHANGES"),
        ]
        posted = self._run_eval(pr, comments, merge_base=MERGE_BASE_SHA)
        self.assertEqual(len(posted), 1)
        self.assertEqual(posted[0]["state"], "failure")

    def test_status_post_http_error_propagates(self) -> None:
        err = urllib.error.HTTPError("https://api.github.com/x", 403, "Forbidden", {}, None)
        with mock.patch.object(rb, "gh_request", side_effect=err):
            with self.assertRaises(urllib.error.HTTPError):
                rb.post_status("owner/repo", HEAD_SHA, "tok", "failure", "revoked")

    def test_workflow_run_resolves_fork_pr_by_head_sha(self) -> None:
        pr = {
            "number": 42,
            "state": "open",
            "head": {"sha": HEAD_SHA, "repo": {"full_name": "contributor/repo"}},
            "base": {"ref": "main", "sha": BASE_SHA},
            "body": "Built-by: gemini-4-neon\n",
        }
        comments = [
            make_comment("claude-opus-5-5", MERGE_BASE_SHA),
            make_comment("gpt-6.2-astra", MERGE_BASE_SHA),
        ]
        pr.setdefault("state", "open")
        for i, item in enumerate(comments, 1):
            item["id"] = i
        posted: list[dict] = []

        def fake_gh(url: str, token: str, method: str = "GET", payload: dict | None = None):
            if url.endswith(f"/commits/{HEAD_SHA}/pulls"):
                return []
            if "/pulls?state=open" in url:
                return [pr]
            if url.endswith("/pulls/42"):
                return pr
            if "/statuses?" in url:
                return []
            if "/compare/" in url:
                return {"merge_base_commit": {"sha": MERGE_BASE_SHA}}
            if "/issues/42/comments" in url:
                return comments
            if f"/statuses/{HEAD_SHA}" in url and method == "POST":
                assert payload is not None
                posted.append(payload)
                return {"state": payload["state"]}
            raise AssertionError(f"Unexpected request: {method} {url}")

        env = {
            "GITHUB_TOKEN": "test-token",
            "GITHUB_REPOSITORY": "owner/repo",
            "PR_NUMBER": "",
            "HEAD_SHA": HEAD_SHA,
        }
        with (
            mock.patch.dict(os.environ, env, clear=False),
            mock.patch.object(rb, "load_policy", return_value={"models": ALLOWLIST}),
            mock.patch.object(rb, "trusted_target", return_value=({"login": "owner", "id": 1}, BASE_SHA)),
            mock.patch.object(rb, "only_open_head", return_value=True),
            mock.patch.object(rb, "gh_request", side_effect=fake_gh),
        ):
            rc = rb.evaluate()
        self.assertEqual(rc, 0)
        self.assertEqual(len(posted), 1)
        self.assertEqual(posted[0]["state"], "success")

    def test_resolve_target_pr_numbers_for_head_sha_and_issue_comment(self) -> None:
        pr = {
            "number": 42,
            "state": "open",
            "head": {"sha": HEAD_SHA, "repo": {"full_name": "contributor/repo"}},
            "base": {"ref": "main", "sha": BASE_SHA},
        }

        def fake_gh(url: str, token: str, method: str = "GET", payload: dict | None = None):
            if url.endswith(f"/commits/{HEAD_SHA}/pulls"):
                return []
            if "/pulls?state=open" in url:
                return [pr]
            raise AssertionError(f"Unexpected request: {method} {url}")

        with mock.patch.object(rb, "gh_request", side_effect=fake_gh):
            self.assertEqual(rb.resolve_target_pr_numbers("owner/repo", "", HEAD_SHA, "tok"), [42])
            self.assertEqual(rb.resolve_target_pr_numbers("owner/repo", "16", "", "tok"), [16])


if __name__ == "__main__":
    unittest.main()
