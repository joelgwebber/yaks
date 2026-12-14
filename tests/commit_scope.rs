//! `yaks commit` on a farm branch stages only paths yaks owns (yaks-6dbd): a
//! stray file at the farm root, such as a `hearth.env` of API keys, is left
//! out, untracked, where it can never be pushed.

mod common;
use common::Repo;
use std::path::Path;

fn tracked(farm: &Path) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(farm)
        .args(["ls-files"])
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn a_stray_file_at_the_farm_root_is_never_committed() {
    let r = Repo::new("commit-scope");
    let farm = std::path::PathBuf::from(r.run(&["path"]).trim());
    std::fs::write(farm.join("hearth.env"), "KEY=secret\n").unwrap();
    std::fs::create_dir_all(farm.join("doks")).unwrap();
    std::fs::write(
        farm.join("doks/x.md"),
        "---\ntype: topic\ntitle: X\ndescription: d.\n---\n\nbody\n",
    )
    .unwrap();

    let said = r.run(&["commit"]);
    assert!(said.contains("hearth.env"), "{said}");
    let files = tracked(&farm);
    assert!(files.contains("doks/x.md"), "{files}");
    assert!(!files.contains("hearth.env"), "{files}");
    assert!(
        farm.join("hearth.env").exists(),
        "the file is left where it was"
    );

    // With nothing but the stray file left, there is nothing to commit.
    let again = r.run(&["commit"]);
    assert!(again.contains("nothing to commit"), "{again}");
    assert!(!tracked(&farm).contains("hearth.env"));
}
