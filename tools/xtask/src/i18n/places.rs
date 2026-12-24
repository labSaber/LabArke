// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! The places that list Arke's languages and can't be made from the list in `arke_lang`, each
//! checked against it. A new language that one of them lacks is reported by name, here and in
//! `cargo xtask i18n check`, instead of being found by a user.
//!
//! - **The READMEs.** A language with `readme: true` has `README.<code>.md`. Their content is an
//!   AI-modified statement now, not a list of language links, so only the file's presence is
//!   checked.
//! - **`.typos.toml`.** When non-English locale lines exist, the rule that stops the spell checker
//!   from reading them lists those languages. With only English and Simplified Chinese left, no
//!   rule is needed.
//! - **The changelogs.** Release notes are written in `arke_notes::LANGS` (English and the two
//!   Chinese ones), a list of its own that a new UI language doesn't change.
//! - **The installer.** Inno Setup has the languages of its own translation files
//!   (`installer/arke.iss`), each added only when this Inno Setup has the file. Each is named as
//!   a language of the list, as its code in lower case without the dash (`zhtw`, `ptbr`).
//! - **The Windows Explorer menu words, the access letters of each menu row** are texts, not
//!   places: they are in `locales/menus.yml` and checked with the menus' table by the app's
//!   `access_tests`.

use std::path::Path;

use anyhow::{Context as _, Result};
use arke_lang::LANGS;

/// Notes languages kept independently of the UI language list.
const NOTES_LANGS: [&str; 3] = ["en", "zh-TW", "zh-CN"];

fn read(root: &Path, name: &str) -> Result<String> {
    std::fs::read_to_string(root.join(name)).with_context(|| name.to_owned())
}

/// What is wrong in the places that list the languages, none when they agree with the list.
pub(super) fn problems(root: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    readmes(root, &mut found);
    typos(root, &mut found)?;
    changelogs(&mut found);
    installer(root, &mut found)?;
    Ok(found)
}

/// The README of a language.
fn readme_name(code: &str) -> String {
    if code == arke_lang::FALLBACK {
        "README.md".to_owned()
    } else {
        format!("README.{code}.md")
    }
}

fn readmes(root: &Path, found: &mut Vec<String>) {
    for lang in LANGS {
        let name = readme_name(lang.code);
        let there = root.join(&name).is_file();
        let code = lang.code;
        if lang.readme && !there {
            found.push(format!(
                "{name}: {code} has `readme: true`, but the file isn't there"
            ));
        } else if !lang.readme && there {
            found.push(format!(
                "{name}: it is there, but {code} has `readme: false`"
            ));
        }
    }
}

fn typos(root: &Path, found: &mut Vec<String>) -> Result<()> {
    let text = read(root, ".typos.toml")?;
    let start = "(?m)^  (";
    let Some(from) = text.find(start).map(|at| at + start.len()) else {
        return Ok(());
    };
    let list = text[from..].split("): ").next().unwrap_or_default();
    for name in list.split('|') {
        if !arke_lang::codes().any(|code| code == name) {
            found.push(format!(".typos.toml: {name} is not a language of the list"));
        }
    }
    Ok(())
}

fn changelogs(found: &mut Vec<String>) {
    for code in arke_notes::LANGS {
        if !NOTES_LANGS.contains(&code) {
            found.push(format!(
                "arke_notes::LANGS: {code} is not a language of the notes"
            ));
        }
    }
}

fn installer(root: &Path, found: &mut Vec<String>) -> Result<()> {
    let text = read(root, "installer/arke.iss")?;
    let mut in_languages = false;
    for line in text.lines() {
        if line.starts_with('[') {
            in_languages = line.trim() == "[Languages]";
        } else if in_languages && let Some(rest) = line.strip_prefix("Name: \"") {
            let name = rest.split('"').next().unwrap_or_default();
            let known = LANGS
                .iter()
                .any(|lang| lang.code.to_ascii_lowercase().replace('-', "") == name);
            if !known {
                found.push(format!(
                    "installer/arke.iss: language {name} is not one of the list"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a failing test should stop right there")]
mod tests {
    use super::*;

    /// A tree with just the files this reads, in the shape the repository has them.
    fn tree(readme: &str, typos: &str, iss: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| std::fs::write(dir.path().join(name), text).unwrap();
        for lang in LANGS.iter().filter(|lang| lang.readme) {
            write(&readme_name(lang.code), readme);
        }
        write(".typos.toml", typos);
        std::fs::create_dir_all(dir.path().join("installer")).unwrap();
        write("installer/arke.iss", iss);
        dir
    }

    #[test]
    fn a_tree_that_follows_the_list_has_no_problems() {
        let iss = "[Languages]\nName: \"zhcn\"; x\n[Messages]\n";
        let dir = tree("AI-modified build", "[default]\n", iss);
        assert_eq!(problems(dir.path()).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn names_the_place_that_lacks_a_language() {
        let typos = "extend-ignore-re = [\"(?m)^  (th): .*$\"]\n";
        let dir = tree("AI-modified build", typos, "[Languages]\nName: \"klingon\"; x\n");
        let found = problems(dir.path()).unwrap();
        let has = |start: &str| found.iter().any(|p| p.contains(start));
        assert!(has(".typos.toml: th is not a language"), "{found:?}");
        assert!(has("language klingon"), "{found:?}");
        if let Some(lang) = LANGS.iter().find(|l| l.readme) {
            std::fs::remove_file(dir.path().join(readme_name(lang.code))).unwrap();
            let found = problems(dir.path()).unwrap();
            assert!(
                found.iter().any(|p| p.contains("has `readme: true`")),
                "{found:?}"
            );
        }
    }
}
