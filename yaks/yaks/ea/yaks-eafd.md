---
id: yaks-eafd
title: migrate test assumes an actor resolves; fails on CI with no git identity (blocked v0.0.43 release)
status: shorn
type: bug
priority: 1
created: '2026-12-01T15:32:47Z'
tags:
- tests
- release
---

Release run 46676011622 for v0.0.43 failed in `migrate::tests::a_farm_branch_moves_to_the_branch_root_then_shards_each_move_a_commit_of_its_own` (src/migrate.rs ~1988): it asserts every migrate commit carries `Yaks-Actor:`, but `commit_all` writes that trailer only when `actor::resolve_detail` finds one, and the CI runner has no git user.name, no YAKS_ACTOR and no harness env. Locally it passes because DELTA_THREAD_TITLE or ~/.gitconfig supply one. Repro: HOME=$(mktemp -d) GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 env -u DELTA_THREAD_TITLE -u DELTA_CURRENT_THREAD_ID cargo test a_farm_branch_moves. Same class as yaks-045c.

#### 2026-12-01T15:46:36Z

*delta:Investigate missing 0.0.43 release on np · kind: move · from: hairy · to: shaving · thread: ksQQZNh5wx2ESzq6cI44ZihvEJLOAIqgw5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

#### 2026-12-01T15:46:37Z

*delta:Investigate missing 0.0.43 release on np*

Fixed in e316f98d (local main, not pushed): the test asserts Mechanical: migrate always, and Yaks-Actor: <actor> exactly when actor::resolve_detail finds one. Full `cargo test --workspace --locked` passes with HOME=tmp, GIT_CONFIG_GLOBAL=/dev/null, no DELTA_* env (the CI shape) and normally. To ship v0.0.43: push main, move the tag (git tag -f v0.0.43 && git push -f origin v0.0.43; nothing was published, npm latest is still 0.0.42).

#### 2026-12-01T16:22:51Z

*delta:Investigate missing 0.0.43 release on np · kind: change*

v0.0.43 released: run 46684668140 (the x86_64-apple-darwin job needed one rerun, no runner was acquired), published to npm.

#### 2026-12-01T16:29:10Z

*delta:Investigate missing 0.0.43 release on np · kind: move · from: shaving · to: shorn · thread: ksQQZNh5wx2ESzq6cI44ZihvEJLOAIqgw5IBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

#### 2026-12-03T17:46:32Z

*sched-1 · kind: change · section: none*

No user-facing change: e316f98d fixed a test's actor assertion for CI.
