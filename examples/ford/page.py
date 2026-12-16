"""Bundle the same Rust/Wasm build for a hosted player or offline file review."""

import base64
import html
import sys
from pathlib import Path

out = Path(sys.argv[1])
shell = Path(__file__).with_name("review.html").read_text()
icon = Path(__file__).with_name("assets") / "icon.png"
shell = shell.replace("__ICON__", "data:image/png;base64," + base64.b64encode(icon.read_bytes()).decode())
(out / "index.html").write_text(shell)
standalone = shell
for name in ("input.js", "ford.js"):
    source = (out / name).read_text().replace("</script", "<\\/script")
    standalone = standalone.replace(f'<script src="./{name}"></script>', f"<script>{source}</script>")
notices = [p.read_text() for p in sorted((out / "licenses").glob("*.txt"))]
standalone = standalone.replace(
    "</body>", '<template id="licenses">' + html.escape("\n".join(notices)) + "</template></body>"
)
(out.parent / "moonford.html").write_text(standalone)
