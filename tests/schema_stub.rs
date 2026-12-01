//! `YAKS_DIR` at the schema stub `yaks migrate` leaves at `<root>/.yaks/`
//! (yaks-dc7c): it is not a farm root, and the refusal says so and names the
//! real one, instead of reading the stub's schema number as the farm's and
//! advising `migrate` or `pull`.

mod common;
use assert_cmd::Command;
use std::path::{Path, PathBuf};

/// A scratch farm root on `root_schema`, with a stub at `<root>/.yaks`
/// holding `stub_schema` and a README, as `yaks migrate` leaves it.
fn farm_with_stub(tag: &str, root_schema: &str, stub_schema: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("yaks-stub-{tag}-{}", std::process::id()));
    common::cleanup(&dir);
    std::fs::create_dir_all(dir.join(".yaks")).unwrap();
    std::fs::write(dir.join("config.yaml"), "herd: yak\n").unwrap();
    std::fs::write(dir.join("schema"), format!("{root_schema}\n")).unwrap();
    std::fs::write(dir.join(".yaks/schema"), format!("{stub_schema}\n")).unwrap();
    std::fs::write(dir.join(".yaks/README.md"), "This directory is a stub.\n").unwrap();
    dir.canonicalize().unwrap()
}

fn list_with_yaks_dir(cwd: &Path, yaks_dir: &Path) -> std::process::Output {
    Command::cargo_bin("yaks")
        .unwrap()
        .current_dir(cwd)
        .env("XDG_DATA_HOME", common::data_home(cwd))
        .env("XDG_CACHE_HOME", common::cache_home(cwd))
        .env("YAKS_SKILLS_AUTOSYNC", "0")
        .env("YAKS_ACTOR", "tester")
        .env("YAKS_DIR", yaks_dir)
        .arg("list")
        .output()
        .unwrap()
}

fn assert_names_real_root(root: &Path, stub_schema: &str) {
    let out = list_with_yaks_dir(root, &root.join(".yaks"));
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("not a farm root"), "{err}");
    assert!(
        err.contains(&format!("The farm is {}", root.display())),
        "{err}"
    );
    // Nothing about schemas, migrating or pulling: none of it applies.
    let stub_number = format!("schema {stub_schema}");
    for word in ["migrate", "pull", "is on schema", stub_number.as_str()] {
        assert!(!err.contains(word), "{word:?} in: {err}");
    }
    common::cleanup(root);
}

#[test]
fn a_stub_under_a_current_root_names_the_root() {
    let root = farm_with_stub("plain", "11", "11");
    assert_names_real_root(&root, "11");
}

#[test]
fn an_old_stub_under_a_current_root_gives_no_schema_advice() {
    let root = farm_with_stub("old", "11", "9");
    assert_names_real_root(&root, "9");
}

#[test]
fn the_root_itself_still_opens() {
    let root = farm_with_stub("root", "11", "9");
    let out = list_with_yaks_dir(&root, &root);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    common::cleanup(&root);
}

#[test]
fn a_real_old_farm_dir_is_still_a_migration_refusal() {
    // `.yaks/` holding a config.yaml is a pre-schema-9 farm, not a stub.
    let root = farm_with_stub("realold", "11", "9");
    std::fs::write(root.join(".yaks/config.yaml"), "herd: yak\n").unwrap();
    let out = list_with_yaks_dir(&root, &root.join(".yaks"));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("is on schema 9"), "{err}");
    common::cleanup(&root);
}
