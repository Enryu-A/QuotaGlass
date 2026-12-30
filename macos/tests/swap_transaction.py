"""Exercise the exact updater swap shell in an isolated filesystem fixture."""
from pathlib import Path
import os
import re
import subprocess
import tempfile

source = (Path(__file__).resolve().parent.parent / "Updates.swift").read_text()
match = re.search(r'let script = """\n(.*?)\n        """', source, re.S)
assert match, "missing updater swap script"
script = "\n".join(line[8:] for line in match.group(1).splitlines())

def check(mode):
    with tempfile.TemporaryDirectory(prefix="quota-swap-") as tmp:
        root = Path(tmp)
        app, old = root / "current.app", root / "previous.app"
        stage, alive, refused = root / "new-stage" / "QuotaGlass.app", root / "alive", root / "refused"
        for directory, marker in [(old if mode == "missing-current" else app, "old"), (stage, "new")]:
            directory.mkdir(parents=True)
            (directory / "id").write_text(marker)
        tools = root / "tools"
        tools.mkdir()
        mocks = {
            "open": """#!/bin/sh
if [ "$TEST_MODE" = good ] && [ "$(cat "$1/id")" = new ]; then touch "$TEST_ALIVE"; fi
exit 0
""",
            "pkill": "#!/bin/sh\nexit 0\n",
            "sleep": "#!/bin/sh\nexit 0\n",
            "defaults": """#!/bin/sh
printf '%s' "$4" > "$TEST_REFUSED"
""",
            "mv": """#!/bin/sh
if [ "$TEST_MODE" = movefail ] && [ "$1" = "$TEST_APP" ] && [ "$2" = "$TEST_OLD" ]; then exit 1; fi
if [ "$TEST_MODE" = restorefail ] && [ "$1" = "$TEST_OLD" ] && [ "$2" = "$TEST_APP" ]; then exit 1; fi
exec /bin/mv "$@"
""",
        }
        for name, body in mocks.items():
            path = tools / name
            path.write_text(body)
            path.chmod(0o755)
        env = dict(os.environ, PATH=str(tools) + ":/usr/bin:/bin",
                   TEST_MODE=mode, TEST_APP=str(app), TEST_OLD=str(old),
                   TEST_ALIVE=str(alive), TEST_REFUSED=str(refused))
        result = subprocess.run(
            ["/bin/sh", "-c", script, "fixture", "99999999", str(app),
             str(stage), str(old), str(alive), "2026.1230.1", "fixture.invalid"],
            env=env, capture_output=True, timeout=15,
        )
        if mode == "good":
            assert result.returncode == 0 and (app / "id").read_text() == "new"
            assert not old.exists() and not refused.exists()
        elif mode == "failed":
            assert result.returncode == 0 and (app / "id").read_text() == "old"
            assert not old.exists() and refused.read_text() == "2026.1230.1"
        elif mode == "movefail":
            assert result.returncode != 0 and (app / "id").read_text() == "old"
            assert not refused.exists()
        elif mode == "missing-current":
            assert result.returncode != 0 and (old / "id").read_text() == "old"
            assert not refused.exists()
        else:
            assert result.returncode != 0 and (old / "id").read_text() == "old"
            assert (Path(str(stage) + ".failed") / "id").read_text() == "new"
            assert not refused.exists()
        print("PASS isolated swap:", mode)

if __name__ == "__main__":
    for scenario in ["good", "failed", "movefail", "restorefail", "missing-current"]:
        check(scenario)
