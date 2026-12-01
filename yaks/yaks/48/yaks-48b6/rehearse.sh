#!/bin/bash
# Rehearse schema 11 on a fresh clone of the real farm. Never touches the real farm.
set -u
Y=${Y:-/Users/joel/src/yaks/.delta/worktrees/w862zyhvzvf3/yaks/target/release/yaks}
O=/Users/joel/.cargo/bin/yaks
F=$($O path)
R=/tmp/s11-farm; E=/tmp/s11-ev/out
rm -rf $R /tmp/s11-cache /tmp/s11-cache-old $E; mkdir -p $E
git clone -q "$F" $R && cd $R && git config user.name rehearsal && git config user.email r@localhost
git remote remove origin   # so nothing can reach the real farm
export YAKS_DIR=$R YAKS_ACTOR=schema11-1
count() {
  echo "path links to yaks: $(grep -rhoE '\]\(/[a-z0-9]+/yaks/[^)]*\)' --include=*.md . | wc -l)"
  echo "prose mentions (bare ids outside links/code, naive grep): $(grep -rhoE '(^|[^[/(a-z0-9-])yaks-[0-9a-f]{4}([^]0-9a-z/.-]|$)' --include=*.md yaks doks sessions | wc -l)"
  echo "updated: lines in yaks: $(grep -rh '^updated:' --include=*.md yaks | wc -l)"
}
{ echo "## before"; XDG_CACHE_HOME=/tmp/s11-cache-old count; } > $E/counts.txt
XDG_CACHE_HOME=/tmp/s11-cache-old YAKS_NO_AUTOCOMMIT=1 $O list --sort modified --all </dev/null > $E/before-list.txt 2>&1
for y in yaks-7e32 yaks-3b08; do XDG_CACHE_HOME=/tmp/s11-cache-old YAKS_NO_AUTOCOMMIT=1 $O refs $y --incoming </dev/null > $E/before-refs-$y.txt 2>&1; done
XDG_CACHE_HOME=/tmp/s11-cache-old $O doctor </dev/null > $E/before-doctor.txt 2>&1
XDG_CACHE_HOME=/tmp/s11-cache-old $O check </dev/null > $E/before-check.txt 2>&1
export XDG_CACHE_HOME=/tmp/s11-cache
$Y migrate --dry-run </dev/null > $E/dry-run.txt 2>&1
$Y migrate </dev/null > $E/migrate.txt 2>&1
git status --short > $E/status-after.txt
git log --stat -3 > $E/log-stat-3.txt
git show -M --stat HEAD~2 | tail > $E/move-tail.txt
git show -M --name-status --format= HEAD~2 | cut -f1 | sort | uniq -c > $E/move-kinds.txt
git show --format= -U0 HEAD | grep '^[-+]' | grep -v '^[-+][-+]' | grep -v '^-updated:' | sort | uniq -c | sort -rn > $E/fields-diff-beyond-updated.txt
{ echo "## after"; count; } >> $E/counts.txt
echo "shard dirs: $(ls yaks/yaks | wc -l)" > $E/shards.txt
for d in yaks/yaks/*/; do echo "$(ls $d | wc -l) $d"; done | sort -rn | head -3 >> $E/shards.txt
echo "entries in yaks/yaks/: $(ls yaks/yaks | wc -l)" >> $E/shards.txt
YAKS_NO_AUTOCOMMIT=1 $Y list --sort modified --all </dev/null > $E/after-list.txt 2>&1
for y in yaks-7e32 yaks-3b08; do YAKS_NO_AUTOCOMMIT=1 $Y refs $y --incoming </dev/null > $E/after-refs-$y.txt 2>&1; done
$Y doctor </dev/null > $E/after-doctor.txt 2>&1
$Y check </dev/null > $E/after-check.txt 2>&1
$Y migrate </dev/null > $E/migrate-again.txt 2>&1
git status --short > $E/status-again.txt
git log --oneline -1 > $E/head-again.txt
echo done
