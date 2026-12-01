# yaks-e3b1: before / after, scratch farm

Before: binary built from base d64fb598. After: this change. Same scratch farm (one yak, one dok, one source, one session note).

## `yaks show yak-4311 --json` (before)

```json
{
  "status": "hairy",
  "id": "yak-4311",
  "title": "First yak",
  "type": "task",
  "priority": 3,
  "created": "2026-11-30T17:10:40Z",
  "updated": "2026-11-30T17:47:19Z",
  "tags": [
    "a"
  ],
  "needs": "human",
  "description": "[att](yak-4311/att.txt)\n\n#### 2026-11-30T17:47:19Z\n\n*json-1 · kind: ask · needs: human*\n\nasked: needs human\n\nq?",
  "notes": [
    {
      "ts": "2026-11-30T17:47:19Z",
      "actor": "json-1",
      "meta": {
        "kind": "ask",
        "needs": "human"
      },
      "text": "asked: needs human\n\nq?"
    }
  ]
}
```

## `yaks show yak-4311 --json` (after)

```json
{
  "kind": "yak",
  "path": "yak/yaks/yak-4311.md",
  "status": "hairy",
  "id": "yak-4311",
  "title": "First yak",
  "type": "task",
  "priority": 3,
  "created": "2026-11-30T17:10:40Z",
  "updated": "2026-11-30T17:47:19Z",
  "tags": [
    "a"
  ],
  "needs": "human",
  "fields": {
    "id": "yak-4311",
    "title": "First yak",
    "status": "hairy",
    "type": "task",
    "priority": 3,
    "created": "2026-11-30T17:10:40Z",
    "updated": "2026-11-30T17:47:19Z",
    "tags": [
      "a"
    ],
    "needs": "human"
  },
  "description": "[att](yak-4311/att.txt)\n\n#### 2026-11-30T17:47:19Z\n\n*json-1 · kind: ask · needs: human*\n\nasked: needs human\n\nq?",
  "notes": [
    {
      "ts": "2026-11-30T17:47:19Z",
      "actor": "json-1",
      "meta": {
        "kind": "ask",
        "needs": "human"
      },
      "text": "asked: needs human\n\nq?"
    }
  ],
  "modified": "2026-11-30T17:47:20Z"
}
```

## `yaks show doks/d1.md --json` (before)

```json
{
  "path": "doks/d1.md",
  "hash": "b05dca4157f5",
  "type": "note",
  "title": "D one",
  "description": null,
  "herd": null,
  "fields": {
    "type": "note",
    "title": "D one",
    "created": "2026-11-30T17:10:44Z",
    "tags": [
      "t1"
    ]
  },
  "body": ""
}
```

## `yaks show doks/d1.md --json` (after)

```json
{
  "kind": "dok",
  "path": "doks/d1.md",
  "hash": "b05dca4157f5",
  "type": "note",
  "title": "D one",
  "description": null,
  "herd": null,
  "tags": [
    "t1"
  ],
  "fields": {
    "type": "note",
    "title": "D one",
    "created": "2026-11-30T17:10:44Z",
    "tags": [
      "t1"
    ]
  },
  "body": "",
  "modified": "2026-11-30T17:10:44Z"
}
```

## `yaks source list --json` (before)

```json
[
  {
    "dir": "sources/2026-11-30-e5d53b3a-a-source",
    "title": "A source",
    "media_type": "text/plain",
    "resource": "http://x.test/a",
    "fields": {
      "type": "source",
      "title": "A source",
      "description": "Saved copy of http://x.test/a",
      "media_type": "text/plain",
      "size": 13,
      "sha256": "e5d53b3ad5222924d553116e1e5a18dabd3b17f04ca0ddd74297a0bc3586234f",
      "sources": [
        {
          "id": "web",
          "resource": "http://x.test/a",
          "last_modified": "2026-11-30T17:10:43Z",
          "retrieved": "2026-11-30T17:10:44Z"
        }
      ],
      "generated": {
        "by": "json-1",
        "at": "2026-11-30T17:10:44Z"
      }
    }
  }
]
```

## `yaks source list --json` (after)

```json
[
  {
    "kind": "source",
    "path": "sources/2026-11-30-e5d53b3a-a-source.md",
    "type": "source",
    "title": "A source",
    "description": "Saved copy of http://x.test/a",
    "herd": null,
    "tags": [],
    "fields": {
      "type": "source",
      "title": "A source",
      "description": "Saved copy of http://x.test/a",
      "media_type": "text/plain",
      "size": 13,
      "sha256": "e5d53b3ad5222924d553116e1e5a18dabd3b17f04ca0ddd74297a0bc3586234f",
      "sources": [
        {
          "id": "web",
          "resource": "http://x.test/a",
          "last_modified": "2026-11-30T17:10:43Z",
          "retrieved": "2026-11-30T17:10:44Z"
        }
      ],
      "generated": {
        "by": "json-1",
        "at": "2026-11-30T17:10:44Z"
      }
    },
    "media_type": "text/plain",
    "resource": "http://x.test/a",
    "dir": "sources/2026-11-30-e5d53b3a-a-source",
    "modified": "2026-11-30T17:10:44Z"
  }
]
```

## `yaks find hello --json` (before)

```json
[
  {
    "path": "sources/2026-11-30-e5d53b3a-a-source.md",
    "kind": "sources",
    "title": "A source",
    "line": 16,
    "text": "hello source"
  }
]
```

## `yaks find hello --json` (after)

```json
[
  {
    "kind": "source",
    "path": "sources/2026-11-30-e5d53b3a-a-source.md",
    "title": "A source",
    "line": 16,
    "text": "hello source",
    "found_in": "sources"
  }
]
```

## `yaks api --json` (after)

```json
{
  "version": "0.0.42",
  "contract": 1
}
```
