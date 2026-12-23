"""Regression tests for the consolidated macOS validation contract."""
import shutil
import tempfile
import unittest
from pathlib import Path

from check_macos_workflow import WORKFLOWS, check


class MacWorkflowTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.workflows = Path(self.temp.name)
        for name in ('macos', 'checks', 'geometry', 'desktop', 'renderer'):
            shutil.copyfile(WORKFLOWS / f'{name}.yml', self.workflows / f'{name}.yml')

    def mutate(self, name, before, after):
        path = self.workflows / f'{name}.yml'
        text = path.read_text()
        self.assertIn(before, text)
        path.write_text(text.replace(before, after, 1))
        with self.assertRaises(AssertionError):
            check(self.workflows)

    def test_complete_configuration(self):
        self.assertEqual(check(self.workflows), 13)

    def test_missing_suite_command_fails(self):
        self.mutate('macos', 'run: cargo test --manifest-path graphics/render/Cargo.toml --locked',
                    'run: true')

    def test_error_override_fails(self):
        self.mutate('macos', 'name: Core tests\n', 'name: Core tests\n        continue-on-error: true\n')

    def test_skip_fails(self):
        self.mutate('macos', 'name: Core tests\n', 'name: Core tests\n        if: false\n')

    def test_non_arm_runner_fails(self):
        self.mutate('macos', 'runs-on: macos-latest', 'runs-on: macos-15-intel')

    def test_duplicate_matrix_fails(self):
        self.mutate('geometry', 'os: [ubuntu-latest, windows-latest]',
                    'os: [ubuntu-latest, macos-latest, windows-latest]')

    def test_missing_runner_temp_setup_fails(self):
        self.mutate('macos', '>> "$GITHUB_ENV"', '> /dev/null')

    def test_unscoped_cleanup_fails(self):
        self.mutate('macos', 'test "$CARGO_TARGET_DIR" = "$RUNNER_TEMP/formwright-mac-target"',
                    'test -n "$CARGO_TARGET_DIR"')


if __name__ == '__main__':
    unittest.main()
