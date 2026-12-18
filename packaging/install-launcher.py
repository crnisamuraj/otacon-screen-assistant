"""Install a menu entry for this checkout's built executable (no root required)."""
import os
from pathlib import Path
import tempfile

base = Path(__file__).resolve().parent
binary = base.parent / "build" / "otacon-screen-assistant"
if not os.access(binary, os.X_OK):
    raise SystemExit("Build the application first with make.")
data = Path(os.environ.get("XDG_DATA_HOME") or (Path.home() / ".local/share"))
target = data / "applications" / "io.otacon.ScreenAssistant.desktop"
# Escape the Exec argument first, then escape backslashes for the desktop entry.
escaped = str(binary).replace("%", "%%")
for char in ('\\', '"', chr(96), '$'):
    escaped = escaped.replace(char, '\\' + char)
exec_line = 'Exec="' + escaped.replace('\\', '\\\\') + '"'
entry = (base / target.name).read_text().replace("Exec=otacon-screen-assistant", exec_line)
# The source-checkout launcher installs only the desktop entry.
entry = entry.replace("Icon=io.otacon.ScreenAssistant", "Icon=camera-photo")
target.parent.mkdir(parents=True, exist_ok=True)
with tempfile.NamedTemporaryFile(mode="w", dir=target.parent, delete=False) as output:
    output.write(entry)
    tmp = Path(output.name)
try:
    # An unexpected existing installation belongs to the user.
    try:
        os.link(tmp, target)
    except FileExistsError:
        if target.read_text() != entry:
            raise SystemExit(f"Different launcher already exists: {target}")
finally:
    tmp.unlink()
print(target)
