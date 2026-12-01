---
id: yaks-925b
title: 'Research: Graphicle (code graph + model-written wiki) and what yaks takes from it'
status: shorn
type: task
priority: 3
created: '2026-12-01T16:11:58Z'
tags:
- research
- links
- perf
---

Evaluate Graphicle (github.com/Graphicle-AI/graphicle): run it locally on yaks, build its model-written wiki through LiteLLM, and decide what yaks takes: symbol links and drift checks, archaeology (yaks-64c4), source file finding and search (yaks-a131, yaks-d1b7). Findings go in /doks/research/graphicle.md.

#### 2026-12-01T16:12:06Z

*graphicle-eval · kind: move · from: hairy · to: shaving · thread: ksQQvprx9QcmRf-L7RbbrbEIWZLOAHicRZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: hairy -> shaving

[graphicle-wiki-store-article](yaks-925b/graphicle-wiki-store-article.txt)

#### 2026-12-01T16:17:31Z

*graphicle-eval*

Findings in [/doks/research/graphicle.md](/doks/research/graphicle.md), five sources saved (README, wiki, pack and fix docs, doc_stale.rs, all at commit 081e94e). Graphicle 0.1.19 ran from `~/.local/graphicle-eval/` (`rm -rf` removes it); the wiki build cost about $3.80 on claude-sonnet-5-5 via LiteLLM, and one article is attached as `.txt`.

Decision (Joel, 2026-12-01): model-generated content stays out of the farm, left to the user's agent; symbol-level links and drift are worth doing. Recommendation: take the ideas, not the code. Filed yaks-2b9f (symbol anchors), yaks-7fbd (code-moved by symbol), yaks-ff3c (yaks blame); measurement notes on yaks-64c4, yaks-a131, yaks-d1b7. Not measured: ripgrep (not installed), a `fix` run.

#### 2026-12-01T16:17:32Z

*graphicle-eval · kind: move · from: shaving · to: shorn · thread: ksQQvprx9QcmRf-L7RbbrbEIWZLOAHicRZIBxBCA0aLJyrhJPreUvVwLftHG*

moved: shaving -> shorn

