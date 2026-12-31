---
id: yaks-a6dd
title: Markdown rendering bugs nested in quotes
status: hairy
type: bug
priority: 3
created: '2026-12-31T01:35:07Z'
tags:
- markdown
---

Things like this:
```
Has access to
 • Download, modify, and permanently delete your mail. (IMAP/POP)
 • Send mail from you. (SMTP)
 • Download, modify, and permanently delete your contacts and contact groups. (CardDAV)
 • Download, modify, and permanently delete your calendars and events. (CalDAV)
```

Render like this:
```
▎ Has access to • Download, modify, and permanently delete your mail. (IMAP/POP) • Send mail from you.
▎ (SMTP) • Download, modify, and permanently delete your contacts and contact groups. (CardDAV) •
▎ Download, modify, and permanently delete your calendars and events. (CalDAV)
```

It would be nice if all markdown constructs rendered properly within (multiply) nested quote blocks.
