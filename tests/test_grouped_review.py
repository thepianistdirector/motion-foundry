# SPDX-License-Identifier: AGPL-3.0-only
"""Run the actual trusted reader against in-memory GitHub responses."""
import hashlib
import json
import os
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / ".github/scripts"))
import check_review_bound as rb  # noqa: E402

REPO = "owner/project"
OWNER = {"id": 42, "login": "owner"}
HEAD, TIP, BASE, TARGET = (x * 40 for x in "abcd")
ASTRA, OPUS, NEON = "gpt-6.3-astra", "claude-opus-5-5", "gemini-4-neon"
BODY = f"Built-by: {ASTRA}\nBuild-effort: high"
DIGEST, QUOTA = "a" * 64, "b" * 64


def digest(body):
    return hashlib.sha256(body.strip().encode()).hexdigest()


def comments(records):
    return [dict(id=i, user=OWNER, created_at="2026-12-12T00:00:00Z", updated_at="2026-12-12T00:00:00Z",
                 body=rb.MARKER + "\n```json\n" + json.dumps(record) + "\n```")
            for i, record in enumerate(records, 1)]


class GroupedReview(unittest.TestCase):
    def setUp(self):
        self.pr = dict(state="open", merged=False, number=7, user=OWNER, body=BODY,
                       head={"sha": HEAD, "repo": {"full_name": REPO}},
                       base={"sha": BASE, "ref": "stack", "repo": {"full_name": REPO}})
        self.repo = dict(owner=OWNER, full_name=REPO, default_branch="main")
        self.policy = json.loads((ROOT / ".github/review-models.json").read_text())
        self.run = dict(id=88, event="pull_request", path=".github/workflows/ci.yml",
                        head_sha=HEAD, head_repository={"full_name": REPO}, repository={"full_name": REPO},
                        status="completed", conclusion="success", pull_requests=[{"number": 7}])
        self.parent = dict(sha=HEAD, parents=[{"sha": "3" * 40}])
        self.targets = [self.pr]
        self.branch = TARGET
        self.tip = TIP
        self.after = self.pr
        self.stale = False
        self.make_records(True)

    def make_records(self, fixed):
        pin = dict(candidate=HEAD, reviewed="3" * 40 if fixed else HEAD, base=BASE,
                   opus="APPROVE", astra="FINDINGS" if fixed else "CLEAR", round=3, digest=DIGEST)
        self.archive = dict(repository=REPO, quotaEvidence=QUOTA, pulls={"7": pin}, sources={})
        self.policy["groupedReviews"] = self.archive
        self.records = []
        steps = []
        common = dict(head_sha=HEAD, base_sha=BASE, author_model=ASTRA, author_effort="high",
                      round=3, evidence_sha256=DIGEST, pr_body_sha256=digest(BODY))
        for i in ([1, 2, 3] if fixed else [3]):
            sha = str(i) * 40 if fixed else HEAD
            sources = {"opus": str(2*i-1) * 64, "astra": str(2*i) * 64}
            self.archive["sources"][str(i)] = sources
            steps.append(dict(round=i, head_sha=sha, base_sha=BASE,
                              technical=len(self.records)+1, supplementary=len(self.records)+2))
            for role, model in [("opus", OPUS), ("astra", ASTRA)]:
                verdict = pin[role]
                self.records.append(dict(common, head_sha=sha, round=i, reviewer_model=model,
                                         review_id=sources[role], effort="high", verdict=verdict,
                                         findings=["F" + str(i)] if verdict == "FINDINGS" else []))
        final = dict(common, mode="neon-quota-outage", quota_evidence_sha256=QUOTA,
                     target_sha=TARGET, repo=REPO, pull_number=7)
        if fixed:
            fixes = [dict(id="F" + str(i), finding="Lost precision", correction="Preserve tick weights",
                          test="cargo test ticks", before="FAIL returned 2", after="PASS returned 0")
                     for i in (1, 2, 3)]
            final.update(kind="builder_correction", verdict="BUILDER_FIXED", reviewed_parent=pin["reviewed"],
                         checks="cargo test", check_run_id=88, rounds=steps, fixes=fixes)
        else:
            final.update(kind="grouped_review", verdict="RECORDED", technical=1, supplementary=2)
        self.records.append(final)

    def run_reader(self, rows=None, *, history=None, event=None):
        api = "https://api.github.com/repos/" + REPO
        posts = []
        reads = 0

        def get(url, token, method="GET", payload=None):
            nonlocal reads
            key = url.removeprefix(api)
            if method == "POST":
                self.assertEqual(key, "/statuses/" + HEAD)
                self.assertEqual(payload["context"], "review-bound")
                posts.append(payload["state"])
                if isinstance(history, list):
                    history.insert(0, dict(payload, creator={"login": "github-actions[bot]"}))
                return {}
            self.assertEqual(method, "GET")
            if key.startswith(f"/commits/{HEAD}/statuses?"):
                if history is False:
                    raise OSError("Status history unavailable")
                start = (int(key.split("&page=")[1]) - 1) * 100
                return (history or [])[start:start+100]
            if key == "/pulls/7":
                reads += 1
                return self.pr if reads == 1 else self.after
            if key.startswith("/compare/"):
                a, b = key[9:].split("...")
                if a == TARGET:
                    return {"merge_base_commit": {"sha": BASE}}
                return {"merge_base_commit": {"sha": BASE if self.stale else a}}
            if key.startswith("/issues/7/comments?"):
                return comments(self.records) if rows is None else rows
            if key.startswith("/pulls?"):
                return self.targets
            return {"": self.repo, "/commits/" + HEAD: self.parent, "/actions/runs/88": self.run,
                    "/branches/main": {"commit": {"sha": self.tip}},
                    "/branches/stack": {"commit": {"sha": self.branch}}}[key]

        def git(args, **kwargs):
            if args == ["git", "rev-parse", "HEAD"]:
                return TIP
            self.assertEqual(args, ["git", "show", "HEAD:.github/review-models.json"])
            return json.dumps(self.policy)

        env = dict(GITHUB_SHA=TIP, GITHUB_REPOSITORY=REPO, PR_NUMBER="7", GITHUB_TOKEN="offline")
        if event:
            env.update(GITHUB_EVENT_NAME="issue_comment", GITHUB_EVENT_PATH="event.json")
        with (mock.patch("builtins.open", mock.mock_open(read_data=json.dumps(event))),
              mock.patch.dict(os.environ, env, clear=True), mock.patch.object(rb, "gh_request", side_effect=get),
              mock.patch.object(rb.subprocess, "check_output", side_effect=git)):
            rb.evaluate()
        self.assertLessEqual(len(posts), 1)
        return posts[0] if posts else None

    def test_real_archive_has_only_the_corrected_candidate(self):
        actual = json.loads((ROOT / ".github/review-models.json").read_text())["groupedReviews"]
        self.assertEqual(set(actual["pulls"]), {"91"})
        self.assertEqual(actual["pulls"]["91"]["astra"], "FINDINGS")
        self.assertEqual(actual["pulls"]["91"]["candidate"], "2aabb91526283b4aa5b3d684770510c17d60d83c")

    def test_archived_direct_and_corrected(self):
        for fixed in (True, False):
            self.make_records(fixed)
            self.assertEqual(self.run_reader(), "success")
            for archive in ({}, None, dict(self.archive, repository="another/project")):
                with mock.patch.dict(self.policy, groupedReviews=archive):
                    self.assertEqual(self.run_reader(), "failure")
            with mock.patch.dict(self.archive["pulls"]["7"], candidate=BASE):
                self.assertEqual(self.run_reader(), "failure")
            for changes in [dict(target_sha=BASE), dict(pull_number=8), dict(quota_evidence_sha256=""),
                            dict(mode="manual"), dict(pr_body_sha256=DIGEST), dict(evidence_sha256=QUOTA)]:
                with mock.patch.dict(self.records[-1], changes):
                    self.assertEqual(self.run_reader(), "failure")

    def test_late_revocation_between_results_or_after_receipt(self):
        for fixed in (False, True):
            for offset in (-2, -1, 99):
                self.make_records(fixed)
                record = self.records[-1]["rounds"][-1] if fixed else self.records[-1]
                if offset == -2:
                    record["supplementary"] += 1
                self.records.insert(offset, dict(self.records[-3], verdict="CHANGES"))
                self.assertEqual(self.run_reader(), "failure")

    def test_missing_malformed_edited_or_untrusted(self):
        for i in range(7):
            for patch in [dict(body=rb.MARKER + " invalid"), dict(updated_at="edited"),
                          dict(user=dict(OWNER, id=9)), dict(user=dict(OWNER, login="visitor"))]:
                rows = comments(self.records)
                rows[i].update(patch)
                self.assertEqual(self.run_reader(rows), "failure")
            self.assertEqual(self.run_reader([r for r in comments(self.records) if r["id"] != i+1]), "failure")

    def test_strict_reviews_and_proofs(self):
        for i, changes in [(0, dict(effort="low")), (1, dict(review_id="9" * 64)),
                           (2, dict(round=True)), (3, dict(verdict="UNVERIFIED")),
                           (4, dict(reviewer_model=ASTRA)), (4, dict(verdict="CHANGES")),
                           (5, dict(findings=[])), (5, dict(verdict="CLEAR")),
                           (6, dict(reviewed_parent=HEAD)), (6, dict(checks="")), (6, dict(check_run_id=True))]:
            with mock.patch.dict(self.records[i], changes):
                self.assertEqual(self.run_reader(), "failure")
        for field in ("finding", "correction", "test", "before", "after"):
            with mock.patch.dict(self.records[-1]["fixes"][0], {field: ""}):
                self.assertEqual(self.run_reader(), "failure")
        self.stale = True
        self.assertEqual(self.run_reader(), "failure")

    def test_parent_and_ci_provenance(self):
        for patch in [dict(head_sha=BASE), dict(path="other.yml"), dict(event="push"),
                      dict(repository={"full_name": "wrong"}), dict(head_repository={"full_name": "wrong"}),
                      dict(conclusion="failure"), dict(status="in_progress"), dict(pull_requests=[])]:
            with mock.patch.dict(self.run, patch):
                self.assertEqual(self.run_reader(), "failure")
        for parents in [[], [{"sha": BASE}], self.parent["parents"] * 2]:
            with mock.patch.dict(self.parent, parents=parents):
                self.assertEqual(self.run_reader(), "failure")

    def test_external_only_for_ordinary_approvals(self):
        self.pr.update(body="Human contribution", user={"id": 8})
        self.records = [dict(head_sha=HEAD, base_sha=BASE, round=1, author_model="external",
                             pr_body_sha256=digest(self.pr["body"]), reviewer_model=m,
                             verdict="APPROVE", effort="high") for m in (OPUS, NEON)]
        self.assertEqual(self.run_reader(), "success")
        self.pr["user"] = OWNER
        self.assertEqual(self.run_reader(), "failure")
        self.pr["user"] = {"id": 8}
        self.records[0]["author_effort"] = "high"
        self.assertEqual(self.run_reader(), "failure")
        self.make_records(True)
        self.assertEqual(self.run_reader(), "failure")

    def test_external_fork_and_policy_draft_cannot_use_archive(self):
        self.pr["user"] = {"id": 8}
        self.assertEqual(self.run_reader(), "failure")
        self.pr["user"] = OWNER
        self.pr["head"]["repo"]["full_name"] = "fork/project"
        self.assertEqual(self.run_reader(), "failure")
        self.assertNotIn("92", json.loads((ROOT / ".github/review-models.json").read_text())["groupedReviews"]["pulls"])

    def test_binding_and_revocation_of_current_votes(self):
        self.records = [dict(head_sha=HEAD, base_sha=BASE, round=3, author_model=ASTRA,
                             pr_body_sha256=digest(BODY), author_effort="high", reviewer_model=m,
                             verdict="APPROVE", effort="high") for m in (OPUS, NEON)]
        self.assertEqual(self.run_reader(), "success")
        for replacement in (BODY + " changed", BODY + "\nBuilt-by-effort: high",
                            BODY.replace(ASTRA, "gpt-6"), BODY.replace(ASTRA, "gpt-6.2-astra")):
            with mock.patch.dict(self.pr, body=replacement):
                self.assertEqual(self.run_reader(), "failure")
        for change in (dict(effort="low"), dict(reviewer_model="unknown"),
                       dict(mode="neon-quota-outage", reviewer_model=None)):
            self.records.append(dict(self.records[0], verdict="CHANGES", **change))
            self.assertEqual(self.run_reader(), "failure")
            self.records.pop()
        for bad in ("null", "{}", "{", "true", "[]"):
            rows = comments(self.records)
            rows.append(dict(rows[0], id=3, body=rb.MARKER + "\n```json\n" + bad + "\n```"))
            self.assertEqual(self.run_reader(rows), "failure")
        self.records.append(dict(self.records[0], verdict="CHANGES", mode="neon-quota-outage"))
        del self.records[-1]["reviewer_model"]
        self.assertEqual(self.run_reader(), "failure")

    def test_direct_needs_clean_independent_results(self):
        self.make_records(False)
        for i, change in [(0, dict(verdict="CHANGES")), (0, dict(findings=["F1"])),
                          (0, dict(effort="medium")), (1, dict(verdict="APPROVE")),
                          (1, dict(review_id=self.records[0]["review_id"])),
                          (1, dict(verdict="UNVERIFIED")), (1, dict(pr_body_sha256=QUOTA)),
                          (2, dict(technical=2)), (2, dict(supplementary=1))]:
            with mock.patch.dict(self.records[i], change):
                self.assertEqual(self.run_reader(), "failure")

    def test_live_input_and_ambiguous_heads(self):
        self.after = dict(self.pr, state="closed")
        self.assertIsNone(self.run_reader())
        self.after = dict(self.pr, body=BODY+" edited")
        self.assertEqual(self.run_reader(), "failure")
        self.after = self.pr
        self.targets = [self.pr, dict(self.pr, number=8)]
        self.assertEqual(self.run_reader(), "failure")
        self.targets = [self.pr]
        self.tip = BASE
        self.assertEqual(self.run_reader(), "failure")
        self.tip = TIP
        self.branch = BASE
        self.assertEqual(self.run_reader(), "failure")

    def ordinary(self):
        return [dict(head_sha=HEAD, base_sha=BASE, round=3, author_model=ASTRA,
                     pr_body_sha256=digest(BODY), author_effort="high", reviewer_model=model,
                     verdict="APPROVE", effort="high") for model in (OPUS, NEON)]

    def test_linked_scope(self):
        for i in range(6):
            for field, value in (("repo", "owner/other"), ("pr_number", 8), ("pull_number", 8),
                                 ("target_sha", TIP), ("pr_number", True)):
                with self.subTest(index=i, field=field), mock.patch.dict(self.records[i], {field: value}):
                    self.assertEqual(self.run_reader(), "failure")
        with mock.patch.dict(self.records[1], repo=REPO, pr_number=7, pull_number=7, target_sha=TARGET):
            self.assertEqual(self.run_reader(), "success")

    def test_stale_correction(self):
        prior = dict(self.records[-1], head_sha="e"*40)
        for k in ("kind", "mode"):
            del prior[k]
        votes = self.ordinary()
        self.assertEqual(self.run_reader(comments(self.records[:-1] + [prior] + votes)), "success")
        self.assertEqual(self.run_reader(comments([prior, votes[0]])), "failure")
        for head in (HEAD, None, "not-a-sha"):
            self.assertEqual(self.run_reader(comments([dict(prior, head_sha=head)] + votes)), "failure")

    def test_deleted_withdrawal(self):
        history = []
        votes = self.ordinary()
        rows = comments(votes + [dict(votes[0], verdict="CHANGES")])
        self.assertEqual(self.run_reader(rows, history=history), "failure")
        history[:0] = [{"context": "other"}] * 100
        self.assertEqual(self.run_reader(rows[:-1], history=history), "failure")
        self.assertEqual(self.run_reader(rows[:-1], history=history), "failure")
        # Fresh independent evidence can replace the lost history.
        new = [dict(row, id=row["id"]+3) for row in rows[:2]]
        self.assertEqual(self.run_reader(rows[:2]+new[:1], history=history), "failure")
        self.assertEqual(self.run_reader(rows[:2]+new, history=history), "success")

    def test_marker_removed(self):
        history = []
        rows = comments(self.records + [dict(self.records[-3], head_sha=HEAD, verdict="CHANGES")])
        self.assertEqual(self.run_reader(rows, history=history), "failure")
        rows[-1].update(body="Edited", updated_at="later")
        self.assertEqual(self.run_reader(rows, history=history), "failure")

    def test_removal_before_first_read(self):
        for action in ("deleted", "edited"):
            history = []
            votes = self.ordinary()
            rows = comments(votes + [dict(votes[1], verdict="CHANGES")])
            gone = rows.pop()
            event = dict(action=action, issue={"number": 7}, comment=gone)
            if action == "edited":
                event["changes"] = {"body": {"from": gone["body"]}}
                gone.update(body="Edited", updated_at="later")
                rows.append(gone)
            with self.subTest(action=action):
                self.assertEqual(self.run_reader(rows, history=history, event=event), "failure")
                self.assertEqual(self.run_reader(rows, history=history), "failure")

    def test_unreadable_history_blocks_success(self):
        self.assertEqual(self.run_reader(history=False), "failure")

    def test_append_only_evidence_and_non_owner_edits(self):
        history = []
        votes = self.ordinary()
        rows = comments(votes)
        self.assertEqual(self.run_reader(rows[:1], history=history), "failure")
        self.assertEqual(self.run_reader(rows, history=history), "success")
        event = dict(action="deleted", issue={"number": 7}, comment=dict(rows[0], user={"id": 8}, id=3))
        self.assertEqual(self.run_reader(rows, history=history, event=event), "success")
        self.assertEqual(self.run_reader([], history=history), "failure")
