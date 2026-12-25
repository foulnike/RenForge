"""Exercise the embedded Ren'Py logger with the Python 3 compatibility alias."""

import tempfile
import textwrap
import unittest
from pathlib import Path
from types import SimpleNamespace


class CoverageLoggerTest(unittest.TestCase):
    def test_renpy_unicode_alias(self):
        source = Path(__file__).resolve().parents[1] / "src-tauri/src/coverage.rs"
        logger = source.read_text(encoding="utf-8").split('const LOGGER: &str = r#"', 1)[1]
        logger = textwrap.dedent(logger.split('"#;', 1)[0])
        with tempfile.TemporaryDirectory() as root:
            context = SimpleNamespace(init_phase=False)
            runtime = dict(
                unicode=str,
                config=SimpleNamespace(basedir=root),
                renpy=SimpleNamespace(
                    game=SimpleNamespace(context=lambda: context), predicting=lambda: False
                ),
                _renforge_coverage_build="test",
                _renforge_coverage_log_name="coverage.log",
                _renforge_say_map={"Start": "Начать"},
                _renforge_ui_map={},
            )
            exec(logger, runtime)
            log = runtime["_renforge_log_uncovered"]
            log("say", "Реплика")
            log("say", "Реплика")
            log("ui", "Начать")
            self.assertEqual(
                (Path(root) / "coverage.log").read_text(encoding="utf-8"),
                "test\tsay\tmiss\tРеплика\ntest\tui\toutput\tНачать\n",
            )


if __name__ == "__main__":
    unittest.main()
