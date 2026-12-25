use crate::{db, models::MigrationReport};
use rusqlite::{params, Connection, OpenFlags};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub(crate) struct Source {
    name: String,
    translated: u32,
    #[serde(skip)]
    path: PathBuf,
}

fn readonly(path: &Path) -> Result<Connection, String> {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| e.to_string())
}

fn language(conn: &Connection, key: &str) -> Option<String> {
    // Older projects may have no project_meta table at all.
    conn.query_row("SELECT value FROM project_meta WHERE key=?1", [key], |r| {
        r.get::<_, String>(0)
    })
    .ok()
    .filter(|s| !s.is_empty())
}

fn sources(new: &str, old: &str) -> Result<Vec<Source>, String> {
    let dest = db::active_db_path(new);
    if !dest.is_file() {
        return Err("update_extract_first".into());
    }
    let destination = readonly(&dest)?;
    if !destination
        .query_row("SELECT EXISTS(SELECT 1 FROM translations)", [], |r| {
            r.get::<_, bool>(0)
        })
        .map_err(|e| e.to_string())?
    {
        return Err("update_extract_first".into());
    }
    let folder = Path::new(old);
    let root = if folder.ends_with(".renforge") {
        folder.parent().unwrap_or(folder)
    } else {
        folder
    };
    if root.canonicalize().ok() == Path::new(new).canonicalize().ok() {
        return Err("update_same_folder".into());
    }
    // Match the destination pair, regardless of which pair was last open in the old game.
    let mut candidates = Vec::new();
    if dest.parent().is_some_and(|p| p.ends_with(".renforge")) {
        candidates.push(root.join(".renforge").join(dest.file_name().unwrap()));
    }
    candidates.push(root.join("renforge.db"));
    let mut result = Vec::new();
    for path in candidates.into_iter().filter(|p| p.is_file()) {
        let conn = readonly(&path)?;
        if ["source_language", "target_language"].iter().any(|key| {
            language(&destination, key)
                .zip(language(&conn, key))
                .is_some_and(|(a, b)| !a.eq_ignore_ascii_case(&b))
        }) {
            continue;
        }
        let translated = conn.query_row(
            "SELECT count(*) FROM translations WHERE translation IS NOT NULL AND translation <> ''",
            [], |r| r.get(0),
        ).map_err(|e| e.to_string())?;
        result.push(Source {
            name: path.file_name().unwrap().to_string_lossy().into_owned(),
            translated,
            path,
        });
    }
    Ok(result)
}

#[tauri::command]
pub(crate) async fn migration_sources(
    new_project_path: String,
    old_project_path: String,
) -> Result<Vec<Source>, String> {
    sources(&new_project_path, &old_project_path)
}

#[tauri::command]
pub(crate) async fn migrate_translations(
    new_project_path: String,
    old_project_path: String,
    source_name: String,
) -> Result<MigrationReport, String> {
    let source = sources(&new_project_path, &old_project_path)?
        .into_iter()
        .find(|s| s.name == source_name)
        .ok_or("update_no_source")?;
    migrate(&new_project_path, &source.path)
}

pub fn migrate_translations_core(new: String, old: String) -> Result<MigrationReport, String> {
    let source = sources(&new, &old)?
        .into_iter()
        .next()
        .ok_or("update_no_source")?;
    migrate(&new, &source.path)
}

struct Line {
    id: String,
    file: String,
    text: String,
    translation: String,
    review: bool,
}

fn lines(conn: &Connection) -> rusqlite::Result<Vec<Line>> {
    let mut stmt = conn.prepare(
        "SELECT id, file_path, original, coalesce(translation, ''), status IS 'outdated'
         FROM translations ORDER BY rowid",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Line {
            id: r.get(0)?,
            file: r.get(1)?,
            text: r.get(2)?,
            translation: r.get(3)?,
            review: r.get(4)?,
        })
    })?;
    rows.collect()
}

fn migrate(new: &str, path: &Path) -> Result<MigrationReport, String> {
    let old = lines(&readonly(path)?).map_err(|e| e.to_string())?;
    let mut conn = db::get_db_conn(new).map_err(|e| e.to_string())?;
    transfer(&old, &mut conn).map_err(|e| e.to_string())
}

fn transfer(old: &[Line], conn: &mut Connection) -> rusqlite::Result<MigrationReport> {
    let tx = conn.transaction()?;
    let new = lines(&tx)?;
    let mut report = MigrationReport::default();
    let mut by_id = HashMap::new();
    let mut by_text = HashMap::new();
    let mut new_counts = HashMap::new();
    for row in &new {
        *new_counts.entry(row.text.as_str()).or_insert(0usize) += 1;
    }
    let mut by_file: HashMap<&str, Vec<&Line>> = HashMap::new();
    for row in old {
        by_id.insert(row.id.as_str(), row);
        // Keep duplicates in the index as ambiguous, even if only one is translated.
        by_text
            .entry(row.text.as_str())
            .and_modify(|v| *v = None)
            .or_insert(Some(row));
        if !row.translation.is_empty() {
            report.old_unused += 1;
        }
        // Never reuse an exact match as a fuzzy suggestion for a different line.
        if !new_counts.contains_key(row.text.as_str()) {
            by_file.entry(&row.file).or_default().push(row);
        }
    }

    let mut used = HashSet::new();
    let mut update = tx.prepare(
        "UPDATE translations SET translation=?1, status=?2, prev_original=?3
         WHERE id=?4 AND (translation IS NULL OR translation='')",
    )?;
    for row in &new {
        let original = row.text.as_str();
        let same_id = by_id
            .get(row.id.as_str())
            .copied()
            .filter(|old| old.text == original);
        let source = if let Some(matches) = by_text.get(original) {
            same_id.or_else(|| matches.filter(|_| new_counts[original] == 1))
        } else if row.translation.is_empty() {
            let mut best = None;
            let mut score = 0.7;
            let mut known = false;
            for candidate in by_file
                .get(row.file.as_str())
                .into_iter()
                .flatten()
                .copied()
            {
                let similarity = strsim::normalized_levenshtein(original, &candidate.text);
                if similarity <= 0.7 {
                    continue;
                }
                known = true;
                if candidate.translation.is_empty() || used.contains(&candidate.id) {
                    continue;
                }
                if similarity > score {
                    best = Some(candidate);
                    score = similarity;
                } else if similarity == score {
                    best = None;
                }
            }
            if !known {
                report.new_strings += 1;
                continue;
            }
            best
        } else {
            continue;
        };
        let Some(source) = source.filter(|s| !s.translation.is_empty()) else {
            if row.translation.is_empty() {
                report.still_untranslated += 1;
            }
            continue;
        };
        if used.insert(&source.id) {
            report.old_unused -= 1;
        }
        if !row.translation.is_empty() {
            continue;
        }
        let review = source.review || source.text != row.text;
        let status = if review { "outdated" } else { "translated" };
        update.execute(params![
            source.translation,
            status,
            review.then_some(&source.text),
            row.id
        ])?;
        if review {
            report.carried_fuzzy += 1;
        } else {
            report.carried_exact += 1;
        }
    }
    drop(update);
    if report.carried_exact + report.carried_fuzzy > 0 {
        tx.execute_batch("CREATE TABLE IF NOT EXISTS project_meta (key TEXT PRIMARY KEY, value TEXT);
                          INSERT OR REPLACE INTO project_meta (key,value) VALUES ('built_dirty','1');")?;
    }
    tx.commit()?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(rows: &str) -> Connection {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch(&format!(
            "CREATE TABLE translations(id TEXT PRIMARY KEY, file_path TEXT, original TEXT,
             translation TEXT, status TEXT, prev_original TEXT);
             INSERT INTO translations(id,file_path,original,translation) VALUES {rows};"
        ))
        .unwrap();
        c
    }

    #[test]
    fn moved_text_requires_a_unique_match_on_both_sides() {
        let old = fixture(
            "('1','old','Start','Начать'),('2','old','Yes','Да'),
            ('3','old','Yes','Верно'),('4','old','No','Нет'),('5','old','End','Конец')",
        );
        let mut new = fixture(
            "('a','new','Start',NULL),('2','new','Yes',''),('b','new','Yes',''),
            ('c','new','No',''),('d','new','No',''),('e','new','End','Финал')",
        );
        let old = lines(&old).unwrap();
        let report = transfer(&old, &mut new).unwrap();
        assert_eq!(report.carried_exact, 2);
        assert_eq!(report.still_untranslated, 3);
        assert_eq!(report.carried_fuzzy, 0);
        let values: Vec<_> = lines(&new)
            .unwrap()
            .into_iter()
            .map(|r| r.translation)
            .collect();
        assert_eq!(values, ["Начать", "Да", "", "", "", "Финал"]);
        assert_eq!(transfer(&old, &mut new).unwrap().carried_exact, 0);
    }

    #[test]
    fn changed_text_is_reviewed_and_cannot_steal_an_exact_match() {
        let old = fixture(
            "('1','a','Open the door','Открыть дверь'),
            ('2','b','Close the door','Закрыть дверь')",
        );
        let mut new = fixture(
            "('1','a','Open the door!',''),('3','c','Open the door',''),
            ('2','b','Close the door!','')",
        );
        let report = transfer(&lines(&old).unwrap(), &mut new).unwrap();
        assert_eq!((report.carried_exact, report.carried_fuzzy), (1, 1));
        let result = lines(&new).unwrap();
        assert!(result[0].translation.is_empty());
        assert_eq!(result[1].translation, "Открыть дверь");
        assert!(result[2].review);
        assert_eq!(
            new.query_row(
                "SELECT prev_original FROM translations WHERE id='2'",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "Close the door"
        );
    }

    #[test]
    fn selects_matching_pair_before_legacy_even_when_another_pair_is_active() {
        let root = std::env::temp_dir().join(format!(
            "renforge-migration-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let old = root.join("old");
        let new = root.join("new");
        for (dir, pair) in [(&new, "en-ru"), (&old, "en-fr")] {
            std::fs::create_dir_all(dir.join(".renforge")).unwrap();
            std::fs::write(dir.join(".renforge/active"), pair).unwrap();
        }
        for path in [
            new.join(".renforge/en-ru.db"),
            old.join(".renforge/en-ru.db"),
            old.join(".renforge/en-fr.db"),
            old.join("renforge.db"),
        ] {
            Connection::open(path)
                .unwrap()
                .execute_batch(
                    "CREATE TABLE translations(translation TEXT);
                 INSERT INTO translations VALUES ('Test'),(''),(NULL);",
                )
                .unwrap();
        }
        let current = new.to_str().unwrap();
        for folder in [&old, &old.join(".renforge")] {
            let list = sources(current, folder.to_str().unwrap()).unwrap();
            assert_eq!(list.len(), 2);
            assert_eq!(list[0].name, "en-ru.db");
            assert_eq!(list[0].translated, 1);
            assert_eq!(list[1].name, "renforge.db");
        }
        assert!(sources(current, current).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
