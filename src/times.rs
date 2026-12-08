//! Timestamps and the `--since` / duration grammar. Split out of `store`
//! (yaks-f734).

use anyhow::Result;
use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, TimeZone, Utc};

/// Parse a canonical timestamp (as written by `now_iso`) to a UTC instant.
pub fn parse_ts(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

/// Resolve a `--since` spec to an absolute UTC instant, relative to `now`.
/// Accepts a relative duration (an integer then `s`/`m`/`h`/`d`/`w`, e.g. `2h`,
/// `3d`, `1w`), an `YYYY-MM-DD` date (midnight UTC), a naive
/// `YYYY-MM-DDTHH:MM:SS` datetime (UTC), or a full RFC3339 timestamp.
pub fn parse_since(spec: &str, now: DateTime<Utc>) -> Result<DateTime<Utc>> {
    let s = spec.trim();
    if let Some(dt) = parse_relative(s, now) {
        return Ok(dt);
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S") {
        return Ok(Utc.from_utc_datetime(&dt));
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Ok(Utc.from_utc_datetime(&d.and_hms_opt(0, 0, 0).unwrap()));
    }
    anyhow::bail!(
        "could not parse --since '{spec}'; use a duration like 2h/3d/1w, a date (YYYY-MM-DD), or an RFC3339 timestamp"
    )
}

/// A relative duration spec (`<int><unit>`), resolved against `now`. Returns
/// `None` when `spec` is not a number-then-unit token so callers fall back to
/// absolute parsing.
fn parse_relative(spec: &str, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    Some(now - parse_duration(spec)?)
}

/// A duration spec: an integer then `s`/`m`/`h`/`d`/`w` (`30s`, `2h`, `1w`).
/// The one grammar `log --since` (relative form) and `wait --timeout` share.
/// `None` when `spec` is not a number-then-unit token.
pub fn parse_duration(spec: &str) -> Option<Duration> {
    let spec = spec.trim();
    let idx = spec.find(|c: char| c.is_ascii_alphabetic())?;
    if idx == 0 {
        return None;
    }
    let (num, unit) = spec.split_at(idx);
    let n: i64 = num.trim().parse().ok()?;
    Some(match unit {
        "s" => Duration::seconds(n),
        "m" => Duration::minutes(n),
        "h" => Duration::hours(n),
        "d" => Duration::days(n),
        "w" => Duration::weeks(n),
        _ => return None,
    })
}

#[cfg(test)]
mod log_parse_tests {
    use crate::store::*;
    use chrono::{TimeZone, Utc};

    /// `drop_latest_request` cuts only the latest request block, wherever it
    /// sits, and leaves a body that re-parses to the same other notes.
    #[test]
    fn drop_latest_request_cuts_only_the_latest_request_block() {
        let req = |t| request_text(Some(t));
        let a = append_note("Desc.", "t1", Some("x"), &req("old"));
        let b = append_note(&a, "t2", Some("x"), "middle");
        let c = append_note(&b, "t3", Some("j"), &req("new"));
        // Last block: back to `b`, the older request kept.
        assert_eq!(drop_latest_request(&c).as_deref(), Some(b.as_str()));
        // Not last: the following note keeps its header and text.
        let d = append_note(&c, "t4", Some("x"), "after");
        let out = drop_latest_request(&d).unwrap();
        assert_eq!(out, append_note(&b, "t4", Some("x"), "after"));
        // First note on an empty description: the rest stays parseable.
        // A request note with metadata (what `request` writes now) drops too.
        let m = append_note_meta("D.", "t1", Some("x"), &[("kind", "request")], &req("meta"));
        let m = append_note(&m, "t2", Some("x"), "kept");
        assert_eq!(
            drop_latest_request(&m).unwrap(),
            append_note("D.", "t2", Some("x"), "kept")
        );

        let e = append_note("", "t1", None, &req("only"));
        let e = append_note(&e, "t2", None, "kept");
        let out = drop_latest_request(&e).unwrap();
        assert_eq!(description(&out), "");
        assert_eq!(parse_notes(&out).len(), 1);
        assert_eq!(parse_notes(&out)[0].text, "kept");
        // No request: None.
        assert_eq!(drop_latest_request(&b.replace("requested: ", "x")), None);
    }

    #[test]
    fn parse_notes_splits_timestamped_blocks() {
        let body = append_note("Description.", "2026-01-01T00:00:00Z", None, "first note");
        let body = append_note(&body, "2026-01-02T00:00:00Z", None, "second\nspans lines");
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].ts, "2026-01-01T00:00:00Z");
        assert_eq!(notes[0].text, "first note");
        assert_eq!(notes[1].ts, "2026-01-02T00:00:00Z");
        assert_eq!(notes[1].text, "second\nspans lines");
        // Bare notes (no `--as`) carry no actor.
        assert_eq!(notes[0].actor, None);
        assert_eq!(notes[1].actor, None);
    }

    #[test]
    fn append_note_round_trips_actor_and_stays_back_compatible() {
        // An actor is stamped as `[actor]` and parses back out...
        let with = append_note("", "2026-01-01T00:00:00Z", Some("opus@joel"), "did a thing");
        assert!(with.contains("\u{25b8} 2026-01-01T00:00:00Z [opus@joel]"));
        // ...alongside a bare note in the same body, which stays actor-less.
        let body = append_note(&with, "2026-01-02T00:00:00Z", None, "bare");
        let notes = parse_notes(&body);
        assert_eq!(notes[0].actor.as_deref(), Some("opus@joel"));
        assert_eq!(notes[0].ts, "2026-01-01T00:00:00Z");
        assert_eq!(notes[0].text, "did a thing");
        assert_eq!(notes[1].actor, None);
        assert_eq!(notes[1].ts, "2026-01-02T00:00:00Z");
        // An empty/whitespace actor writes the bare form (no empty `[]`).
        let blank = append_note("", "2026-01-03T00:00:00Z", Some("  "), "x");
        assert_eq!(parse_notes(&blank)[0].actor, None);
    }

    #[test]
    fn note_metadata_round_trips_and_plain_notes_are_unchanged() {
        let plain = append_note("D.", "2026-01-01T00:00:00Z", Some("a"), "hi");
        assert_eq!(
            append_note_meta("D.", "2026-01-01T00:00:00Z", Some("a"), &[], "hi"),
            plain
        );
        let body = append_note_meta(
            &plain,
            "2026-01-02T00:00:00Z",
            Some("tex-1"),
            &[
                ("kind", "checkpoint"),
                ("commit", "47076b0"),
                ("note", "a: b"),
            ],
            "Atlas done.\n\n---\n\nA rule inside the text.",
        );
        assert!(body.contains(
            "\u{25b8} 2026-01-02T00:00:00Z [tex-1]\nkind: checkpoint\ncommit: 47076b0\nnote: 'a: b'\n---\n\nAtlas done."
        ));
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2);
        assert!(notes[0].meta.is_empty());
        assert_eq!(notes[0].text, "hi");
        assert_eq!(notes[1].kind(), Some("checkpoint"));
        assert_eq!(notes[1].get("commit"), Some("47076b0"));
        assert_eq!(notes[1].get("note"), Some("a: b"));
        assert_eq!(
            notes[1].text,
            "Atlas done.\n\n---\n\nA rule inside the text."
        );
        // append_entry is the inverse of one parsed entry.
        let rebuilt = notes
            .iter()
            .fold("D.".to_string(), |b, n| append_entry(&b, n));
        assert_eq!(rebuilt, body);
    }

    #[test]
    fn lines_under_the_marker_that_are_not_metadata_stay_text() {
        // Schema-4 shape (text right under the marker), no closing `---`.
        let body = "---\n\u{25b8} 2026-01-01T00:00:00Z\nnote: no rule after\nmore";
        let n = &parse_notes(body)[0];
        assert!(n.meta.is_empty());
        assert_eq!(n.text, "note: no rule after\nmore");
        // Not `key: value` before the `---`: also text.
        let body = "---\n\u{25b8} 2026-01-01T00:00:00Z\nnot a key line\n---\n\nx";
        let n = &parse_notes(body)[0];
        assert!(n.meta.is_empty());
        assert!(n.text.starts_with("not a key line"));
    }

    #[test]
    fn a_fenced_example_of_a_note_is_not_a_note() {
        let text = "Example:\n\n```text\n---\n\u{25b8} 2026-01-09T00:00:00Z [fake]\n\nhi\n```\n\n~~~~\n---\n\u{25b8} 2026-01-09T00:00:00Z [fake2]\n~~~~\n\nend";
        let body = append_note("Desc.", "2026-01-01T00:00:00Z", Some("a"), text);
        let body = append_note(&body, "2026-01-02T00:00:00Z", Some("b"), "next");
        let notes = parse_notes(&body);
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert_eq!(notes[0].text, text);
        assert_eq!(notes[1].actor.as_deref(), Some("b"));
        // A fence in the description is skipped the same way.
        let body = append_note(
            "```\n---\n\u{25b8} 2026-01-09T00:00:00Z\n```",
            "2026-01-01T00:00:00Z",
            None,
            "n",
        );
        assert!(description(&body).ends_with("```"));
        assert_eq!(parse_notes(&body).len(), 1);
    }

    #[test]
    fn an_unclosed_fence_does_not_swallow_later_notes() {
        let body = append_note("D.", "2026-01-01T00:00:00Z", None, "```\nunclosed");
        let body = append_note(&body, "2026-01-02T00:00:00Z", None, "second");
        assert_eq!(parse_notes(&body).len(), 2);
    }

    #[test]
    fn parse_notes_ignores_prose_without_the_marker() {
        let body = "Just a description.\n\nWith a --- rule but no marker line.";
        assert!(parse_notes(body).is_empty());
    }

    #[test]
    fn parse_since_relative_and_absolute() {
        let now = Utc.with_ymd_and_hms(2026, 1, 10, 12, 0, 0).unwrap();
        assert_eq!(
            parse_since("2h", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 10, 10, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("3d", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 7, 12, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("1w", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 3, 12, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("2026-01-05", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 5, 0, 0, 0).unwrap()
        );
        assert_eq!(
            parse_since("2026-01-05T06:30:00Z", now).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 5, 6, 30, 0).unwrap()
        );
        assert!(parse_since("banana", now).is_err());
    }
}
