---
type: source
title: 'Anthropic claude-quickstarts: knowledge-wiki quickstart (prompts, README, notebook) at 4a4224b'
description: Saved copy of https://github.com/anthropics/claude-quickstarts/tree/4a4224bdf0e9cfb3332167b69c90457403813625/managed-agents/knowledge-wiki
file_count: 9
media_type: inode/directory
size: 253367
sha256: da8a4fd099e47fb945707fee4c253f677f328132b55fcbd3894b1867cee01778
sources:
  - id: web
    resource: https://github.com/anthropics/claude-quickstarts/tree/4a4224bdf0e9cfb3332167b69c90457403813625/managed-agents/knowledge-wiki
    last_modified: 2026-12-10T21:19:01Z
    retrieved: 2026-12-10T21:19:05Z
generated: {by: km-research, at: 2026-12-10T21:19:05Z}
---

# Anthropic claude-quickstarts: managed-agents/knowledge-wiki (commit 4a4224b, 2026-11-06)

Anthropic's tutorial for building a "knowledge wiki" (plain markdown in a Managed Agents memory store) from a document corpus with one dynamic workflow: extractors, a resolver, analyzers and one organizer. The vendor's own recorded run and benchmark; not independent.

Saved here (a subset of the folder; scripts, manifests and data fetchers were left out):

- [README.md](README.md): what it is, cost, the 5%-overwrite caveat
- [prompts/analyzer_system.md](prompts/analyzer_system.md): the verify / enrich / organize method
- [prompts/organizer_system.md](prompts/organizer_system.md): the consolidation rules (merge duplicates keeping every fact, CONFLICT marks, index, SKILL.md)
- [prompts/lead_system.md](prompts/lead_system.md), [prompts/baseline_system.md](prompts/baseline_system.md)
- [skill.md](skill.md), [CLAUDE.md](CLAUDE.md): setup guidance for an agent
- [distill_documents_into_knowledge_wiki.ipynb](distill_documents_into_knowledge_wiki.ipynb): the notebook with its recorded outputs; [notebook-text-extract.md](notebook-text-extract.md) is a text extract of it made for reading (not Anthropic's file)
