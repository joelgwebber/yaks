#!/usr/bin/env python3
"""Generate a synthetic yaks farm of realistic yak files, for scale benches.

    scripts/gen-farm.py DIR COUNT [--seed N] [--live PCT] [--flat PCT] [--deps PCT]
        [--chain PCT] [--star PCT]
    YAKS_DIR=DIR yaks list                       # open it as a farm
    printf 'quit\\n' | YAKS_DIR=DIR yaks tui --headless   # time the first frame

DIR becomes a farm directory (config.yaml, schema, .gitignore, `yak/yaks/*.md`,
herd `yak`); it needs no git repo. The shape follows this repo's own farm:

- statuses mostly shorn/dead, some hairy and shaving;
- about 60% of yaks have a parent, in trees a few levels deep (roots take
  about 1 in 8 yaks and become epics with many children);
- 1-3 tags from a small vocabulary, some `depends_on` edges, bodies with a few
  paragraphs, 0-6 notes (moves and plain), and yak-id mentions in bodies;
- 16% of yaks have an attachment directory beside them (`<id>/frame-N.txt`);
- ids are 4 hex digits while they last, then 5 and 6 (no collisions).

Knobs for the shapes that stress a view: `--live PCT` is the share of hairy and
shaving yaks (default 15; the rest are shorn or dead), `--flat PCT` the share
of yaks with no parent (default 40), `--deps PCT` the share with `depends_on`
(default 12), `--chain PCT` the share whose parent is the yak just before
it (deep chains) and `--star PCT` the share parented to the first yak (one huge
family).

Deterministic for a given seed. Used by `src/tui/tests.rs` (ignored timing
test) and as the substrate benchmark's farm.
"""
import os
import random
import sys

TAGS = ["cli", "tui", "perf", "docs", "skills", "release", "git", "bug", "design", "tests", "sync", "doks"]
WORDS = ("farm herd yak shave shear note tree list frame cache index merge sync render parse "
         "store config verify attach dok shed session source label parent child blocked ready "
         "layout viewmodel scroll filter search picker overlay header footer status priority").split()
ACTORS = ["yakherd", "worker-1", "worker-2", "joel", "scout-1"]


def sentence(rng, n):
    return " ".join(rng.choice(WORDS) for _ in range(n)).capitalize() + "."


def ts(rng, day):
    return "2026-%02d-%02dT%02d:%02d:%02dZ" % (
        1 + day // 28 % 11, 1 + day % 28, rng.randrange(24), rng.randrange(60), rng.randrange(60))


def main():
    argv = sys.argv[1:]
    opts = {"--seed": 1, "--live": 15, "--flat": 40, "--deps": 12, "--chain": 0, "--star": 0}
    args = []
    while argv:
        a = argv.pop(0)
        if a in opts:
            opts[a] = int(argv.pop(0))
        else:
            args.append(a)
    seed, live, flat, deps = opts["--seed"], opts["--live"], opts["--flat"], opts["--deps"]
    chain, star = opts["--chain"], opts["--star"]
    if len(args) != 2:
        sys.exit(__doc__)
    out, count = args[0], int(args[1])
    rng = random.Random(seed)
    ydir = os.path.join(out, "yak", "yaks")
    os.makedirs(ydir, exist_ok=True)
    with open(os.path.join(out, "config.yaml"), "w") as f:
        f.write("herd: yak\ndefault_type: task\ndefault_priority: 3\nvim_mode: true\n")
    with open(os.path.join(out, "schema"), "w") as f:
        f.write("10\n")
    with open(os.path.join(out, ".gitignore"), "w") as f:
        f.write(".lock\n")

    ids = []
    seen = set()
    while len(ids) < count:
        digits = 4 if len(ids) < 40000 else 5 if len(ids) < 600000 else 6
        i = "yak-%0*x" % (digits, rng.randrange(16 ** digits))
        if i not in seen:
            seen.add(i)
            ids.append(i)

    for n, yid in enumerate(ids):
        day = n * 300 // max(count, 1)
        # Parent: an earlier yak, biased towards a recent window (trees, not stars),
        # with 1 in 8 yaks a root.
        parent = None
        if n > 0 and rng.random() >= flat / 100:
            if rng.random() < 0.5:
                parent = ids[rng.randrange(max(0, n - 40), n)]
            else:
                parent = ids[rng.randrange(0, max(1, n // 8 + 1))]
        if n > 0 and rng.random() < chain / 100:
            parent = ids[n - 1]
        elif n > 0 and rng.random() < star / 100:
            parent = ids[0]
        status = rng.choice(["hairy"] * 2 + ["shaving"]) if rng.random() < live / 100 else rng.choice(["shorn"] * 2 + ["dead"])
        lines = ["---", "id: " + yid, "title: " + sentence(rng, rng.randrange(3, 9)).rstrip(".").replace(":", " -"),
                 "status: " + status, "type: " + rng.choice(["task", "task", "bug", "feature", "epic"]),
                 "priority: %d" % rng.randrange(1, 5), "created: '%s'" % ts(rng, day),
                 "updated: '%s'" % ts(rng, day + 1)]
        if parent:
            lines.append("parent: " + parent)
        if n > 5 and rng.random() < deps / 100:
            lines.append("depends_on:")
            for d in rng.sample(ids[max(0, n - 60):n], min(n, rng.randrange(1, 3))):
                lines.append("- " + d)
        tags = rng.sample(TAGS, rng.randrange(0, 4))
        if tags:
            lines.append("tags:")
            lines += ["- " + t for t in tags]
        lines.append("---")
        lines.append("")
        for _ in range(rng.randrange(1, 4)):
            para = sentence(rng, rng.randrange(8, 40))
            if n > 5 and rng.random() < 0.3:
                para += " See " + ids[rng.randrange(0, n)] + " and `src/%s.rs`." % rng.choice(WORDS)
            lines += [para, ""]
        for k in range(rng.choice([0, 0, 1, 2, 3, 6])):
            lines += ["#### " + ts(rng, day + k), "", "*%s*" % rng.choice(ACTORS), "", sentence(rng, rng.randrange(6, 30)), ""]
        if rng.random() < 0.16:
            # 16% of yaks carry attachments: a sibling directory `<id>/` of files.
            adir = os.path.join(ydir, yid)
            os.makedirs(adir, exist_ok=True)
            for k in range(rng.randrange(1, 4)):
                with open(os.path.join(adir, "frame-%d.txt" % k), "w") as f:
                    f.write("evidence for %s\n" % yid * rng.randrange(1, 30))
            lines += ["[frame-0](%s/frame-0.txt)" % yid, ""]
        with open(os.path.join(ydir, yid + ".md"), "w") as f:
            f.write("\n".join(lines).rstrip("\n") + "\n")


main()
