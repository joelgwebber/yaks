---
type: session-review
title: GitHub PR artifacts as yak artifact hosting
source: session-note
actor: delta:Research
person: Joel Webber
host: joel
harness: delta
thread: ksQQFy6i3SBnTe2WNyGrX1Cw_ZLOAL48y5IBxBCA0aLJyrhJPreUvVwLftHG
day: 2026-12-17
written: '2026-12-17T02:59:50Z'
good: 2
---

## Summary

Research only, nothing built. Joel asked whether GitHub's new pull request artifacts (public preview, 2026-12-15) could host yak attachments, especially HTML, so GitHub renders them publicly or privately in place of the githubusercontent workaround (`yaks url`, `src/hosting.rs`), which refuses private farms. The answer was no as storage, and maybe as a one-way publish target. Joel decided to leave it aside for now. No yak or dok was filed.

## Turns

- good: assess PR artifacts for yak artifact hosting; confirmed Joel's worry that they live outside git, and pointed to issue artifacts as the closer fit
- good: shelve it and write this note

## Discussion

Sources: the changelog post, docs.github.com `rest/pulls/artifacts` and `pull-requests/reference/pull-request-artifacts`, the `github/gh-pr-artifact` README, and the `gh issue artifact` manual.

What we learned:

- **The data model sits outside git.** An artifact is a named row in GitHub's database on a PR, written with `PUT /repos/{o}/{r}/pulls/{n}/artifacts/{name}` and a body of `{type: generic|embedded_html, body, commit_oid?}`. GitHub keeps the version history. `commit_oid` is only a label: it decides which version shows for the current head, and it can be changed but never removed. Clones, mirrors and Delta clones see nothing.
- **HTML must be one self-contained page**, sent as a single string. You can't host files that refer to each other. Only Markdown artifacts take attachments (images up to 10 MB, videos up to 100 MB), via the same `user-attachments` upload that issue comments use. The docs give no size limit for the body.
- **Viewing happens in GitHub's web pages** at `/pull/N/artifacts/M`, with no plain hosting URL. Access follows repo visibility, so a private repo works for its members. The API needs a login even on public repos. The preview is turned on per user, and it's unknown whether a viewer without it can see the artifact.
- **Issue artifacts** (`gh issue artifact`, already in gh 2.105) are the closer fit. They have the same HTML and Markdown types plus `link` and `plan`, artifacts can be reordered, and each has a shareable URL. A yak is more like an issue than a PR, and the farm branch never has PRs.
- **Storing artifacts there breaks "Files are authoritative".** The only shape that fits yaks is a one-way projection: the file stays in `<herd>/yaks/<s1>/<id>/`, and a command like `yaks publish <id>/x.html` writes it to an issue artifact on one host issue per repo, then records the URL in a note (`kind: published`, `url:`, the farm sha). Losing the GitHub copy is harmless. This is the same idea as the `yaks-tracker` projection.
- **Untested.** Two open questions before any design: can a logged-out viewer, or one without the preview, see an HTML issue artifact? And what's the body size limit? Both need a throwaway issue. That wasn't done, because `joelgwebber/yaks` is public.

## Saved

- nothing: no yak, dok or code was written

## Lessons

- A research session that ends with "leave it aside" still leaves its findings only in this note. If the idea comes back, file a yak and a `doks/research/` dok from this Discussion rather than redoing the research.
