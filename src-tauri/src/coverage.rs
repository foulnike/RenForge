use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, ErrorKind};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) const LOG_NAME: &str = "renforge_uncovered.log";
const BUILD_PREFIX: &str = "# RenForge coverage: ";
static BUILD_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Deserialize, Serialize)]
pub(crate) struct CoverageBuild {
    id: String,
    database: String,
}

impl CoverageBuild {
    pub(crate) fn new(database: &Path) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let sequence = BUILD_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        Self {
            id: format!("{timestamp:x}-{:x}-{sequence:x}", std::process::id()),
            database: database_name(database),
        }
    }

    pub(crate) fn write_header(&self, output: &mut String) -> Result<(), String> {
        let metadata = serde_json::to_string(self).map_err(|e| e.to_string())?;
        output.push_str(BUILD_PREFIX);
        output.push_str(&metadata);
        output.push('\n');
        Ok(())
    }

    fn read_from(runtime: impl BufRead) -> Option<Self> {
        runtime
            .lines()
            .take(2)
            .filter_map(Result::ok)
            .find_map(|line| {
                line.strip_prefix(BUILD_PREFIX)
                    .and_then(|json| serde_json::from_str(json).ok())
            })
    }
}

fn database_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

pub(crate) fn write_logger(output: &mut String, build: Option<&CoverageBuild>) {
    let Some(build) = build else {
        output.push_str("    def _renforge_log_uncovered(chan, s):\n        pass\n");
        return;
    };
    // Build IDs contain only ASCII hex digits and hyphens.
    output.push_str(&format!(
        "    _renforge_coverage_build = \"{}\"\n",
        build.id
    ));
    output.push_str(&format!(
        "    _renforge_coverage_log_name = \"{LOG_NAME}\"\n"
    ));
    output.push_str(LOGGER);
}

const LOGGER: &str = r#"    # RenForge coverage: collect runtime misses for this build.
    _renforge_uncov_seen = set()
    _renforge_coverage_outputs = set(_renforge_say_map.values())
    _renforge_coverage_outputs.update(_renforge_ui_map.values())

    def _renforge_coverage_observing():
        try:
            if renpy.game.context().init_phase:
                return False
        except Exception:
            pass
        try:
            return not renpy.predicting()
        except Exception:
            try:
                return not renpy.display.predict.predicting
            except Exception:
                return True

    def _renforge_log_uncovered(chan, s):
        try:
            _st = (str, unicode)
        except NameError:
            _st = (str,)
        try:
            if not isinstance(s, _st) or not s or not _renforge_coverage_observing():
                return
            # Ren'Py 8 aliases unicode to str. Only Python 2 byte strings need decoding.
            if isinstance(s, bytes):
                s = s.decode("utf-8")
            _k = (chan, s)
            if _k in _renforge_uncov_seen:
                return
            _e = s.replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t")
            # A later hook can receive text already produced by another channel.
            _kind = "output" if s in _renforge_coverage_outputs else "miss"
            import os as _os
            _p = _os.path.join(config.basedir, _renforge_coverage_log_name)
            _f = open(_p, "ab")
            try:
                _line = _renforge_coverage_build + "\t" + chan + "\t" + _kind + "\t" + _e + "\n"
                _f.write(_line.encode("utf-8"))
            finally:
                _f.close()
            _renforge_uncov_seen.add(_k)
        except Exception:
            pass
"#;

#[derive(Debug, Serialize)]
pub struct UncoveredEntry {
    pub chan: String,
    pub text: String,
    pub in_db: bool,
    pub translated: bool,
}

fn unescape_log(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            result.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => result.push('\n'),
            Some('r') => result.push('\r'),
            Some('t') => result.push('\t'),
            Some('\\') => result.push('\\'),
            Some(other) => {
                result.push('\\');
                result.push(other);
            }
            None => result.push('\\'),
        }
    }
    result
}

struct CoverageEvent {
    chan: String,
    text: String,
    is_build_output: bool,
}

impl CoverageEvent {
    fn parse(line: &str, build: &CoverageBuild) -> Option<Self> {
        let mut fields = line.splitn(4, '\t');
        if fields.next()? != build.id {
            return None;
        }
        let chan = fields.next()?;
        if !matches!(chan, "say" | "ui" | "input" | "uitext") {
            return None;
        }
        let is_build_output = match fields.next()? {
            "output" => true,
            "miss" => false,
            _ => return None,
        };
        let text = unescape_log(fields.next()?);
        if text.is_empty() {
            return None;
        }
        Some(Self {
            chan: chan.to_owned(),
            text,
            is_build_output,
        })
    }
}

#[derive(Default)]
struct KnownText {
    needs_delivery: bool,
    already_matches: bool,
}

fn mark_known(known: &mut HashMap<String, KnownText>, text: String, expected: Option<&str>) {
    let matches = expected.map(|expected| expected == text);
    let coverage = known.entry(text).or_default();
    if let Some(matches) = matches {
        coverage.already_matches |= matches;
        coverage.needs_delivery |= !matches;
    }
}

fn known_texts(database: &Path) -> Result<HashMap<String, KnownText>, String> {
    let connection = crate::db::open_db(database).map_err(|e| e.to_string())?;
    let mut query = connection.prepare(
        "SELECT original, alt_texts, translation, status FROM translations WHERE original IS NOT NULL",
    ).map_err(|e| e.to_string())?;
    let mut rows = query.query([]).map_err(|e| e.to_string())?;
    let mut known = HashMap::new();
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let original: String = row.get(0).map_err(|e| e.to_string())?;
        let alternates: Option<String> = row.get(1).map_err(|e| e.to_string())?;
        let translation: Option<String> = row.get(2).map_err(|e| e.to_string())?;
        let status: Option<String> = row.get(3).map_err(|e| e.to_string())?;
        let expected = translation.as_deref().filter(|value| {
            !value.is_empty() && matches!(status.as_deref(), Some("translated" | "outdated"))
        });
        mark_known(&mut known, original, expected);
        if let Some(alternates) =
            alternates.and_then(|value| serde_json::from_str::<Vec<String>>(&value).ok())
        {
            for alternate in alternates.into_iter().filter(|text| !text.is_empty()) {
                mark_known(&mut known, alternate, expected);
            }
        }
    }
    Ok(known)
}

fn classify(event: CoverageEvent, known: Option<&KnownText>) -> Option<UncoveredEntry> {
    // Keep a real source match even when it happens to equal another row's translation.
    if event.is_build_output && known.is_none() {
        return None;
    }
    if known.is_some_and(|line| line.already_matches && !line.needs_delivery) {
        return None;
    }
    Some(UncoveredEntry {
        chan: event.chan,
        text: event.text,
        in_db: known.is_some(),
        translated: known.is_some_and(|line| line.needs_delivery),
    })
}

/// Read runtime misses belonging to the current diagnostic build and language pair.
#[tauri::command]
pub fn read_uncovered(project_path: String) -> Result<Vec<UncoveredEntry>, String> {
    let root = Path::new(&project_path);
    let runtime = match File::open(root.join("game").join("renforge_translations.rpy")) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    let Some(build) = CoverageBuild::read_from(BufReader::new(runtime)) else {
        return Ok(Vec::new());
    };
    let database = crate::db::active_db_path(&project_path);
    if build.database != database_name(&database) {
        return Ok(Vec::new());
    }
    let log = match File::open(root.join(LOG_NAME)) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    let mut seen = HashSet::new();
    let mut events = Vec::new();
    for line in BufReader::new(log).split(b'\n') {
        let line = line.map_err(|e| e.to_string())?;
        if let Some(event) = std::str::from_utf8(&line)
            .ok()
            .and_then(|line| CoverageEvent::parse(line, &build))
        {
            if seen.insert((event.chan.clone(), event.text.clone())) {
                events.push(event);
            }
        }
    }
    if events.is_empty() {
        return Ok(Vec::new());
    }
    let known = known_texts(&database)?;
    Ok(events
        .into_iter()
        .filter_map(|event| {
            let coverage = known.get(&event.text);
            classify(event, coverage)
        })
        .collect())
}

#[tauri::command]
pub(crate) fn clear_uncovered(project_path: String) -> Result<(), String> {
    match fs::remove_file(Path::new(&project_path).join(LOG_NAME)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_events_from_the_current_build() {
        let build = CoverageBuild::new(Path::new(".renforge/original-russian.db"));
        let next = CoverageBuild::new(Path::new(".renforge/original-russian.db"));
        let mut runtime = String::from("# generated\n");
        build.write_header(&mut runtime).unwrap();
        let header = CoverageBuild::read_from(runtime.as_bytes()).unwrap();
        assert_eq!(header.database, "original-russian.db");
        assert_eq!(header.id, build.id);
        let log = format!("{}\tsay\tmiss\tline\\nwith\\tspacing", build.id);
        let event = CoverageEvent::parse(&log, &header).unwrap();
        assert_eq!(event.text, "line\nwith\tspacing");
        assert!(CoverageEvent::parse(&log, &next).is_none());
        assert!(CoverageEvent::parse("say\tlegacy entry", &header).is_none());
    }

    #[test]
    fn drops_translation_echoes_but_keeps_known_source_collisions() {
        let build = CoverageBuild::new(Path::new("renforge.db"));
        let log = format!("{}\tuitext\toutput\tAlready translated", build.id);
        let parse = || CoverageEvent::parse(&log, &build).unwrap();
        assert!(classify(parse(), None).is_none());
        let untranslated_source = KnownText::default();
        let source = classify(parse(), Some(&untranslated_source)).unwrap();
        assert!(source.in_db);
        assert!(!source.translated);
    }

    #[test]
    fn unchanged_text_and_delivery_gaps_are_distinct() {
        let build = CoverageBuild::new(Path::new("renforge.db"));
        let mut known = HashMap::new();
        mark_known(&mut known, "Original".into(), Some("Original"));
        mark_known(&mut known, "Alternative".into(), Some("Original"));
        let original = format!("{}\tsay\tmiss\tOriginal", build.id);
        let alternative = format!("{}\tsay\tmiss\tAlternative", build.id);
        let unextracted = format!("{}\tsay\tmiss\tMissing", build.id);
        assert!(classify(
            CoverageEvent::parse(&original, &build).unwrap(),
            known.get("Original")
        )
        .is_none());
        let delivery = classify(
            CoverageEvent::parse(&alternative, &build).unwrap(),
            known.get("Alternative"),
        )
        .unwrap();
        assert!(delivery.in_db && delivery.translated);
        let candidate =
            classify(CoverageEvent::parse(&unextracted, &build).unwrap(), None).unwrap();
        assert!(!candidate.in_db && !candidate.translated);
    }
}
