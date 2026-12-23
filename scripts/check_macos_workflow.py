"""Require the complete Mac command list and fail-closed hosted runner configuration.

The workflow uses a deliberately simple, fixed-format manifest. No runtime YAML
package is required. The assertions cover the exact commands, platform guard,
scoped compiler cleanup and unconditional invocation on PRs and main pushes.
"""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = ROOT / '.github' / 'workflows'
EXPECTED = [
    'cargo fmt --all --check',
    'cargo clippy --locked --workspace --all-targets -- -D warnings',
    'cargo test --locked --workspace',
    'python scripts/check_replay.py',
]
for manifest in ('graphics/Cargo.toml', 'desktop/raw/Cargo.toml', 'graphics/render/Cargo.toml'):
    EXPECTED += [f'cargo fmt --manifest-path {manifest} --all --check',
                 f'cargo clippy --manifest-path {manifest} --locked --all-targets -- -D warnings',
                 f'cargo test --manifest-path {manifest} --locked']


def check(workflows=WORKFLOWS):
    mac = (workflows / 'macos.yml').read_text()
    assert 'on:\n  pull_request:\n  push:\n    branches: [main]\n' in mac
    assert 'permissions:\n  contents: read\n' in mac
    assert mac.count('runs-on: macos-latest') == 1
    assert 'test "$(uname -s)" = Darwin' in mac
    assert 'test "$(uname -m)" = arm64' in mac
    assert "printf 'CARGO_TARGET_DIR=%s/formwright-mac-target\\n' \"$RUNNER_TEMP\" >> \"$GITHUB_ENV\"" in mac
    assert '${{ runner.' not in mac
    assert mac.count('test "$CARGO_TARGET_DIR" = "$RUNNER_TEMP/formwright-mac-target"') == 2
    assert mac.count('cargo clean --target-dir "$CARGO_TARGET_DIR"') == 2
    assert all(word not in mac for word in ('continue-on-error:', 'if:', 'paths:', 'paths-ignore:'))
    commands = [line.strip()[5:] for line in mac.splitlines()
                if line.strip().startswith('run: ')]
    assert [line for line in commands if line.startswith(('cargo ', 'python '))] == EXPECTED
    for name in ('checks', 'geometry', 'desktop', 'renderer'):
        other = (workflows / f'{name}.yml').read_text()
        assert 'os: [ubuntu-latest, windows-latest]' in other
        assert 'macos-latest' not in other
    return len(EXPECTED)


if __name__ == '__main__':
    print(f'Exactly {check()} existing Mac validation commands retained in one ARM64 job.')
