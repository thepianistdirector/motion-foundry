# SPDX-License-Identifier: AGPL-3.0-only
"""Offline owner receipts, trusted policy selection and audit preflight."""
import copy
import json
import os
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / ".github/scripts"))
import check_review_bound as rb  # noqa: E402

OPUS, ASTRA, NEON = "claude-opus-5-5", "gpt-6.3-astra", "gemini-4-neon"
REPO = "owner/repo"
TIP, BASE, HEAD = ("e" * 40, "b" * 40, "a" * 40)
POLICY = (ROOT / ".github/review-models.json").read_text()
PR = {"number": 7, "user": {"id": 1}, "state": "open", "locked": False,
      "head": {"sha": HEAD}, "base": {"ref": "untrusted-stack", "sha": TIP},
      "body": f"Built-by: {NEON}\n"}


def vote(model, verdict="APPROVE"):
    return dict(reviewer_model=model, effort="high", verdict=verdict)


def approval(model):
    return dict(vote(model), round=3, head_sha=HEAD, base_sha=BASE, author_model=NEON)


def receipt():
    rounds = [dict(round=i, head_sha=str(i) * 40, base_sha=BASE,
                   reviews=[vote(OPUS, verdict), vote(ASTRA, "FINDINGS")],
                   findings=["F1"])
              for i, verdict in enumerate(("CHANGES", "APPROVE", "NEEDS_EVIDENCE"), 1)]
    return dict(pr_number=7, head_sha=HEAD, base_sha=BASE, author_model=NEON,
                round=3, verdict="BUILDER_FIXED", evidence_id="1234abcd" * 8, rounds=rounds,
                corrections=[dict(finding="F1", correction="Preserve the clip start",
                                  command="cargo test start", before="FAIL offset by one tick",
                                  after="PASS exact tick 2")],
                final_reviews=[approval(OPUS), approval(ASTRA)])


def comment(record, login="owner"):
    return {"user": {"login": login, "id": 1},
            "body": rb.MARKER + "\n```json\n" + json.dumps(record) + "\n```"}


def ancestry(repo, base, head, token):
    return BASE if base == TIP else base


def bind_comments(rows, pr):
    """Materialize the original fixture matrix as individually identified owner comments."""
    result = []

    def emit(record, user):
        body = rb.MARKER + "\n```json\n" + json.dumps(record) + "\n```"
        result.append(dict(body=body, user=user))

    for row in rows:
        user = row["user"]
        try:
            data = json.loads(row["body"].split("```json")[1].split("```")[0], object_pairs_hook=rb.unique_fields)
        except ValueError:
            result.append(row)
            continue
        if isinstance(data, dict):
            data["pr_body_sha256"] = rb.body_hash(pr)
            if data.get("verdict") == "BUILDER_FIXED":
                for step in data["rounds"]:
                    pair = step.pop("reviews")
                    ids = step.pop("findings")
                    for role, review in zip(("technical", "supplementary"), pair):
                        step[role] = len(result) + 1
                        emit(dict(review, author_model=data["author_model"], head_sha=step["head_sha"],
                                  round=step["round"], base_sha=step["base_sha"], pr_body_sha256=rb.body_hash(pr),
                                  findings=[] if review["verdict"] == "APPROVE" else ids), user)
                data["fixes"] = [dict(id=c["finding"], finding="Short handle", correction=c["correction"],
                                      test=c["command"], before=c["before"], after=c["after"])
                                 for c in data.pop("corrections")]
                data["evidence_sha256"] = data.pop("evidence_id")
                votes = data.pop("final_reviews")
                emit(data, user)
                for vote in votes:
                    emit(dict(vote, pr_body_sha256=rb.body_hash(pr)), user)
                continue
        emit(data, user)
    return [dict(row, id=i, created_at="now", updated_at="now") for i, row in enumerate(result, 1)]


class Receipts(unittest.TestCase):
    def outcome(self, comments, pr=PR, ancestor=ancestry):
        with (
            mock.patch.object(rb, "trusted_target", return_value=({"login": "owner", "id": 1}, TIP)),
            mock.patch.object(rb, "only_open_head", return_value=True),
            mock.patch.object(rb.subprocess, "check_output", return_value=POLICY) as read,
            mock.patch.object(rb, "gh_request", side_effect=lambda url, _: [] if "/statuses?" in url else pr),
            mock.patch.object(rb, "resolve_merge_base", side_effect=ancestor),
            mock.patch.object(rb, "list_all_comments", return_value=bind_comments(comments, pr)),
            mock.patch.object(rb, "post_status") as post,
        ):
            rb.evaluate_pr(REPO, "owner", 7, "")
        for call in read.call_args_list:
            self.assertNotIn("untrusted-stack", str(call))
        post.assert_called_once()
        self.assertEqual(post.call_args.args[1], HEAD)
        return post.call_args.args[3]

    def test_no_authority_from_candidate_or_untrusted_comments(self):
        pair = [comment(approval(OPUS)), comment(approval(ASTRA))]
        forged = dict(PR, body=PR["body"] + "\n".join(c["body"] for c in pair))
        self.assertEqual(self.outcome([], forged), "failure")
        self.assertEqual(self.outcome([comment(receipt(), "visitor")]), "failure")
        self.assertEqual(self.outcome(pair), "success")
        self.assertEqual(self.outcome(pair + [comment(approval(ASTRA), "visitor")]), "success")

    def test_only_authenticated_complete_chain_with_current_reviews_can_pass(self):
        self.assertEqual(self.outcome([comment(receipt())]), "success")
        for path, bad in [
            (("pr_number",), 8), (("round",), True), (("round",), 2),
            (("evidence_id",), ""), (("rounds",), receipt()["rounds"][:2]),
            (("rounds", 1, "round"), 1), (("rounds", 0, "head_sha"), "short"),
            (("rounds", 2, "head_sha"), HEAD), (("rounds", 0, "base_sha"), TIP),
            (("rounds", 0, "reviews", 0, "verdict"), "CLEAR"),
            (("rounds", 1, "reviews", 1, "verdict"), "APPROVE"),
            (("rounds", 2, "reviews", 0, "effort"), "low"),
            (("rounds", 0, "findings"), []), (("rounds", 0, "findings"), ["missing"]),
            (("corrections",), []), (("corrections", 0, "command"), " "),
            (("corrections", 0, "before"), "PASS"), (("corrections", 0, "after"), "FAIL"),
            (("corrections", 0, "correction"), ""), (("head_sha",), TIP),
            (("base_sha",), TIP), (("author_model",), ASTRA),
            (("final_reviews",), []), (("final_reviews",), [approval(OPUS)]),
            (("final_reviews", 0, "author_model"), ASTRA),
            (("final_reviews", 1, "head_sha"), "3" * 40),
            (("final_reviews", 0, "base_sha"), TIP), (("final_reviews", 1, "round"), 1),
            (("final_reviews", 1, "reviewer_model"), OPUS),
            (("final_reviews", 1, "reviewer_model"), NEON + "-high"),
            (("final_reviews", 1, "verdict"), "CLEAR"),
            (("final_reviews", 1, "verdict"), "NEEDS_EVIDENCE"),
        ]:
            record = receipt()
            branch = record
            for key in path[:-1]:
                branch = branch[key]
            branch[path[-1]] = bad
            if path == ("head_sha",):
                # The old correction and its approvals cannot authorize a new head.
                # Fresh, separately bound approvals are covered by test_stale_correction.
                for vote in record["final_reviews"]:
                    vote["head_sha"] = bad
            with self.subTest(path=path, bad=bad):
                self.assertEqual(self.outcome([comment(record)]), "failure")

    def test_orphaned_round_and_wrong_historical_merge_base(self):
        for invalid in [(TIP, "1" * 40), ("1" * 40, "2" * 40), ("3" * 40, HEAD)]:
            def compare(repo, base, head, token):
                return None if (base, head) == invalid else ancestry(repo, base, head, token)
            self.assertEqual(self.outcome([comment(receipt())], ancestor=compare), "failure")

    def test_invalid_or_revoking_update_does_not_leave_success(self):
        pair = [comment(approval(OPUS)), comment(approval(ASTRA))]
        malformed = comment(approval(OPUS))
        malformed["body"] = malformed["body"].replace('{"', '{"effort":"low","', 1)
        for invalid in [malformed, comment([]), comment(dict(approval(OPUS), effort="medium")),
                        comment(dict(approval(ASTRA), verdict="CHANGES")),
                        comment(dict(receipt(), final_reviews=[]))]:
            with self.subTest(invalid=invalid):
                self.assertEqual(self.outcome(pair + [invalid]), "failure")
        self.assertEqual(self.outcome([comment(receipt()),
                                      comment(dict(approval(OPUS), verdict="CHANGES"))]), "failure")

    def test_author_effort_requires_owner_confirmation(self):
        pair = [dict(approval(model), author_model=ASTRA) for model in (OPUS, NEON)]
        pr = dict(PR, body=f"Built-by: {ASTRA}\nBuild-effort: high")
        self.assertEqual(self.outcome([comment(r) for r in pair], pr), "failure")
        for effort, expected in [("high", "success"), ("low", "failure"), ("xhigh", "failure")]:
            self.assertEqual(self.outcome([comment(dict(r, author_effort=effort)) for r in pair], pr), expected)

    def test_incomplete_owner_record_and_disguised_extra_author(self):
        pair = [comment(approval(OPUS)), comment(approval(ASTRA))]
        self.assertEqual(self.outcome(pair + [comment({"verdict": "CHANGES"})]), "failure")
        other = dict(PR, body=PR["body"] + "  Built-by: gpt-6")
        self.assertEqual(self.outcome(pair, other), "failure")

    def test_contradictory_optional_bindings_cannot_authorize_status(self):
        for change in ({"pr_number": 8}, {"author_effort": "low"}, {"round": 4}):
            with self.subTest(change=change):
                self.assertEqual(self.outcome([comment(approval(OPUS)),
                                               comment(dict(approval(ASTRA), **change))]), "failure")

    def test_publication_rechecks_current_target(self):
        changed = dict(PR, base=dict(PR["base"], sha="f" * 40))
        reads = iter([PR, changed])
        with (
            mock.patch.object(rb, "trusted_target", return_value=({"login": "owner", "id": 1}, TIP)),
            mock.patch.object(rb, "only_open_head", return_value=True),
            mock.patch.object(rb.subprocess, "check_output", return_value=POLICY),
            mock.patch.object(rb, "gh_request", side_effect=lambda url, _: [] if "/statuses?" in url else next(reads)),
            mock.patch.object(rb, "resolve_merge_base", return_value=BASE),
            mock.patch.object(rb, "list_all_comments", return_value=bind_comments([comment(approval(OPUS)), comment(approval(ASTRA))], PR)),
            mock.patch.object(rb, "post_status") as post,
        ):
            rb.evaluate_pr(REPO, "owner", 7, "")
        self.assertNotIn("success", [call.args[3] for call in post.call_args_list])

    def test_default_branch_workflow_has_no_candidate_execution(self):
        workflow = (ROOT / ".github/workflows/review-bound.yml").read_text()
        for part in ("workflow_run:", "issue_comment:", "ref: ${{ github.sha }}",
                     "persist-credentials: false", "statuses: write", "python3 -I -B",
                     "group: review-bound-", "cancel-in-progress: false"):
            self.assertIn(part, workflow)
        for part in ("pull_request_target", "download-artifact", "matrix:", "checkout@v4\n      -"):
            self.assertNotIn(part, workflow)


class Preflight(unittest.TestCase):
    def test_preflight_mode_never_enters_publisher(self):
        env = {"GITHUB_REPOSITORY": REPO, "PR_NUMBER": "7", "GITHUB_TOKEN": "offline"}
        with (
            mock.patch.dict(os.environ, env, clear=True),
            mock.patch.object(rb, "preflight", side_effect=[False, True]),
            mock.patch.object(rb, "evaluate_pr") as publish,
            mock.patch("builtins.print"),
        ):
            self.assertEqual(rb.evaluate(preflight_reviewers=[]), 1)
            self.assertEqual(rb.evaluate(preflight_reviewers=[OPUS + "@high", ASTRA + "@high"]), 0)
            publish.assert_not_called()

    def test_status_links_back_to_consumer(self):
        with (mock.patch.dict(os.environ, {"GITHUB_RUN_ID": "27"}),
              mock.patch.object(rb, "gh_request") as send):
            rb.post_status(REPO, HEAD, "", "failure", "Missing votes")
        self.assertEqual(send.call_args.kwargs["payload"]["target_url"],
                         f"https://github.com/{REPO}/actions/runs/27")

    def test_no_writes_and_no_launch_without_deployed_consumer_and_receipt_path(self):
        api = f"https://api.github.com/repos/{REPO}"
        run = f"https://github.com/{REPO}/actions/runs/27"
        workflow = ".github/workflows/review-bound.yml"
        actor = {"login": "owner", "id": 1}
        author = dict(PR, body=PR["body"] + "Build-effort: high")
        answers = {
            "https://api.github.com/user": actor,
            api: {"default_branch": "main", "archived": False, "owner": actor, "permissions": {"push": True}},
            api + "/branches/main": {"commit": {"sha": TIP}},
            api + "/branches/untrusted-stack": {"commit": {"sha": TIP}},
            api + "/pulls/7": author,
            api + "/actions/workflows/review-bound.yml": {"id": 9, "state": "active", "path": workflow},
            api + f"/commits/{HEAD}/statuses?per_page=100": [
                {"context": "review-bound", "target_url": run, "state": "failure", "description": rb.PENDING,
                 "creator": {"login": "github-actions[bot]"}}],
            api + "/actions/runs/27": {"head_sha": TIP, "status": "completed", "path": workflow, "workflow_id": 9, "conclusion": "success",
                                        "event": "workflow_run"},
            api + "/issues/7/comments?per_page=1": [],
        }

        def check(overrides=None, models=(NEON+"@high", OPUS+"@high", ASTRA+"@high")):
            responses = copy.deepcopy(answers)
            for suffix, answer in (overrides or {}).items():
                responses[suffix if suffix.startswith("https:") else api + suffix] = answer
            with (
                mock.patch.object(rb, "gh_request", side_effect=lambda url, token: responses[url]),
                mock.patch.object(rb, "load_policy", return_value=json.loads(POLICY)),
                mock.patch.object(rb, "resolve_merge_base", return_value=BASE),
                mock.patch.object(rb.subprocess, "check_output", side_effect=[TIP, ""]),
                mock.patch.object(rb, "post_status") as post,
            ):
                result = rb.preflight(REPO, 7, "", models)
            post.assert_not_called()
            return result

        self.assertTrue(check())
        external = dict(PR, user={"id": 8}, body="External contribution")
        plan = ("external", OPUS+"@high", ASTRA+"@high")
        self.assertTrue(check({"/pulls/7": external}, plan))
        self.assertFalse(check({"/pulls/7": dict(external, user=actor)}, plan))
        self.assertFalse(check(models=(NEON+"@xhigh", OPUS+"@high", ASTRA+"@high")))
        for change in [
            {"/actions/workflows/review-bound.yml": {"state": "disabled_manually"}},
            {"/actions/runs/27": {"workflow_id": 9, "head_sha": TIP, "conclusion": "startup_failure"}},
            {"/actions/runs/27": {"workflow_id": 8, "head_sha": TIP, "conclusion": "success",
                                  "event": "workflow_run"}},
            {"/actions/runs/27": {"workflow_id": 9, "head_sha": HEAD, "conclusion": "success",
                                  "event": "workflow_run"}},
            {"/branches/main": {"commit": {"sha": HEAD}}}, {f"/commits/{HEAD}/statuses?per_page=100": []},
            {"/issues/7/comments?per_page=1": None}, {"https://api.github.com/user": {"login": "visitor", "id": 2}},
            {"/pulls/7": dict(PR, locked=True)}, {"/pulls/7": dict(PR, body="Built-by: gpt-6")},
        ]:
            with self.subTest(change=change):
                self.assertFalse(check(change))
        for pair in [(OPUS + "@high", ASTRA + "@low"), (OPUS + "@high", NEON + "@high"),
                     (OPUS + "@high", "unknown:high"), (OPUS + "@high",)]:
            self.assertFalse(check(models=(NEON+"@high",) + pair))
