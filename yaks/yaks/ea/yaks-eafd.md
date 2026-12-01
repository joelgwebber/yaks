---
id: yaks-eafd
title: migrate test assumes an actor resolves; fails on CI with no git identity (blocked v0.0.43 release)
status: hairy
type: bug
priority: 1
created: '2026-12-01T15:32:47Z'
tags:
- tests
- release
---

Release run 46676011622 for v0.0.43 failed in `migrate::tests::a_farm_branch_moves_to_the_branch_root_then_shards_each_move_a_commit_of_its_own` (src/migrate.rs ~1988): it asserts every migrate commit carries `Yaks-Actor:`, but `commit_all` writes that trailer only when `actor::resolve_detail` finds one, and the CI runner has no git user.name, no YAKS_ACTOR and no harness env. Locally it passes because DELTA_THREAD_TITLE or ~/.gitconfig supply one. Repro: HOME=$(mktemp -d) GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 env -u DELTA_THREAD_TITLE -u DELTA_CURRENT_THREAD_ID cargo test a_farm_branch_moves. Same class as yaks-045c.
