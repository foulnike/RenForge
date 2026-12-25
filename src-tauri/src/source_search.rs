use regex::RegexBuilder;
use serde::Serialize;
use std::path::{Component, Path};
use tauri_plugin_shell::ShellExt;

#[derive(Serialize)]
pub(crate) struct Hit {
    file: String,
    line: usize,
    column: usize,
    before: String,
    matched: String,
    after: String,
}

#[derive(Default, Serialize)]
pub(crate) struct Page {
    hits: Vec<Hit>,
    skipped: Vec<String>,
    // Resume at the first unread line without loading the entire result set into Vue.
    completed: usize,
    next_line: usize,
}

pub(crate) fn fresh(cache: &Path, compiled: &Path) -> bool {
    let modified = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    modified(cache)
        .zip(modified(compiled))
        .is_some_and(|(a, b)| a >= b)
}

fn valid(name: &str) -> bool {
    name.ends_with(".rpy")
        && !name.contains(':')
        && Path::new(name)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

fn scan(
    root: &Path,
    files: &[String],
    query: &str,
    start: usize,
    limit: usize,
) -> Result<Page, String> {
    let pattern = RegexBuilder::new(&regex::escape(query))
        .case_insensitive(true)
        .build()
        .map_err(|e| e.to_string())?;
    let mut page = Page::default();
    for (index, file) in files.iter().enumerate() {
        let loose = root.join("game").join(file);
        let path = if loose.is_file() {
            loose
        } else {
            let cache = root.join(".renforge/decomp").join(file);
            if !fresh(&cache, &loose.with_extension("rpyc")) {
                page.skipped.push(file.clone());
                page.completed += 1;
                continue;
            }
            cache
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            page.skipped.push(file.clone());
            page.completed += 1;
            continue;
        };
        let skip = if index == 0 { start } else { 0 };
        for (i, line) in text.lines().enumerate().skip(skip) {
            let Some(m) = pattern.find(line) else {
                continue;
            };
            if page.hits.len() == limit {
                page.next_line = i;
                return Ok(page);
            }
            let left = &line[..m.start()];
            let right = &line[m.end()..];
            let mut before = left.trim_start();
            if let Some((pos, _)) = before.char_indices().rev().nth(55) {
                before = &before[pos..];
            }
            page.hits.push(Hit {
                file: file.clone(),
                line: i + 1,
                column: left.chars().count(),
                before: before.into(),
                matched: m.as_str().into(),
                after: right.chars().take(100).collect(),
            });
        }
        page.completed += 1;
    }
    Ok(page)
}

#[tauri::command]
pub(crate) async fn search_source_batch(
    app: tauri::AppHandle,
    project_path: String,
    files: Vec<String>,
    query: String,
    start: usize,
    limit: usize,
) -> Result<Page, String> {
    if query.trim().is_empty()
        || query.chars().count() > 256
        || !(1..=101).contains(&limit)
        || files.len() > 150
        || !files.iter().all(|s| valid(s))
    {
        return Err("Invalid source search".into());
    }
    let root = Path::new(&project_path);
    let game = root.join("game");
    let cache = root.join(".renforge/decomp");
    let missing: Vec<_> = files
        .iter()
        .filter(|name| {
            let src = game.join(name);
            let compiled = src.with_extension("rpyc");
            !src.is_file() && compiled.is_file() && !fresh(&cache.join(name), &compiled)
        })
        .collect();
    if !missing.is_empty() {
        let output = app
            .shell()
            .sidecar("rpyc_extractor")
            .map_err(|e| e.to_string())?
            .arg("--dir")
            .arg(&game)
            .arg("--out")
            .arg(&cache)
            .arg("--decompile-batch")
            .arg(serde_json::to_string(&missing).map_err(|e| e.to_string())?)
            .output()
            .await
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
    }
    tauri::async_runtime::spawn_blocking(move || {
        scan(Path::new(&project_path), &files, &query, start, limit)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_literal_unicode_and_resume() {
        let root = std::env::temp_dir().join(format!("rf-search-{}", std::process::id()));
        let game = root.join("game");
        let cache = root.join(".renforge/decomp");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(game.join("a.rpy"), "\r\nПривет [Я].\r\nЯ!\n[я].").unwrap();
        std::fs::write(game.join("b.rpyc"), "").unwrap();
        std::fs::write(cache.join("b.rpy"), "[Я].").unwrap();
        let files = vec!["a.rpy".into(), "b.rpy".into(), "missing.rpy".into()];
        let first = scan(&root, &files, "[я].", 0, 1).unwrap();
        assert_eq!((first.hits[0].line, first.hits[0].column), (2, 7));
        assert_eq!(first.completed, 0);
        let next = scan(&root, &files, "[я].", first.next_line, 5).unwrap();
        assert_eq!(next.hits.len(), 2);
        assert_eq!(next.hits[0].line, 4);
        assert_eq!(next.hits[1].file, "b.rpy");
        assert_eq!(next.skipped, ["missing.rpy"]);
        assert!(!valid("../a.rpy"));
        std::fs::remove_dir_all(root).unwrap();
    }
}
