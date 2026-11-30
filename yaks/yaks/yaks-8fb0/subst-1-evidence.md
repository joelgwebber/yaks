# yaks-8fb0 evidence (subst-1)

## Gate 1: zero byte diff, real farm copy

```
$ cp -R "$(yaks path)/." /tmp/subst-1-rt; rm /tmp/subst-1-rt/.git; git init + commit (standalone repo)
$ YAKS_ROUNDTRIP_DIR=/tmp/subst-1-rt cargo test --bin yaks real_farms_round_trip -- --ignored --nocapture
862 yaks and 284 other documents loaded and saved in place
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1425 filtered out; finished in 0.60s
$ git -C /tmp/subst-1-rt diff --stat
(empty)
$ git -C /tmp/subst-1-rt ls-files | grep -c '\.md$'
1146
```

Control, base 4c91ebbf writers on the same copy:  820 files changed, 988 insertions(+), 674 deletions(-)

## Gate 2: one-field edit

Same pass: setting priority on each of the 862 yaks changes exactly the priority: line (asserted). Unit tests: model::task_view_tests.

## Gate 3: startup, first headless frame

```
/tmp/subst-1-10k target/yaks-base: wall median 1.039 s (min 0.881) | user median 0.134 s
/tmp/subst-1-10k target/release/yaks: wall median 1.092 s (min 0.928) | user median 0.150 s
```

## Gate 4

```
cargo fmt --check: clean
snapshot or docshot files changed:        0
```
