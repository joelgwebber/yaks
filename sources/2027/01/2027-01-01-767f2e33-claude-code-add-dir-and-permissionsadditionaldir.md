---
type: source
title: 'Claude Code: --add-dir and permissions.additionalDirectories'
description: Saved copy of https://code.claude.com/docs/en/cli-reference
media_type: text/markdown
size: 1178
sha256: 767f2e33231448e079a8c777ca525811b798b257b6e23bd2d9760c19000fbbcc
sources:
  - id: web
    resource: https://code.claude.com/docs/en/cli-reference
    last_modified: 2027-01-01T19:43:38Z
    retrieved: 2027-01-01T19:43:39Z
generated: {by: pi-yaks, at: 2027-01-01T19:43:39Z}
---

# Claude Code: --add-dir and additionalDirectories

Excerpts of https://code.claude.com/docs/en/cli-reference and /settings, /permissions (fetched 2026-12-31).

- CLI reference: --add-dir Add additional working directories for Claude to read and edit files. Grants file access; Claude Code doesn’t discover most .claude/ configuration from these directories. Validates that each path exists as a directory. You can’t add most network paths , such as \\server\share . To persist these directories across sessions, set permissions.additionalDirectories in settings claude --add-dir ../apps ../lib --advisor <model> The advisor is deprecated and turns off starting in January 2027. Enable the server-s
- Settings:  key, the telemetry export variables never apply from the shared file either, apart from a few off values; see Variables Claude Code ignores in env . The key waits for trust. permissions.allow rules, permissions.additionalDirectories , extraKnownMarketplaces , and most env values apply only after each teammate trusts the folder . Until then they still see prompts and don’t get plugins from a marketplace the file declares. deny and ask rules apply right awa
