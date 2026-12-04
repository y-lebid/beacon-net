"""Render the English and Ukrainian Markdown guides to PDFs with Chromium."""

from __future__ import annotations

import base64
from html import escape
from pathlib import Path
from posixpath import normpath
import re
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"
GUIDES = (
    ("beacon-v2.0.0rc1-en.md", "beacon-v2.0.0rc1-en.pdf", "en"),
    ("beacon-v2.0.0rc1-uk.md", "beacon-v2.0.0rc1-uk.pdf", "uk"),
)


def find_browser() -> str:
    for name in ("chrome", "chromium", "chromium-browser", "msedge"):
        found = shutil.which(name)
        if found:
            return found
    candidates = (
        Path("C:/Program Files/Google/Chrome/Application/chrome.exe"),
        Path("C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"),
    )
    for candidate in candidates:
        if candidate.is_file():
            return str(candidate)
    raise SystemExit("Chromium, Chrome, or Edge is required to generate the guide PDFs.")


def inline_markup(value: str) -> str:
    value = escape(value)
    value = re.sub(r"`([^`]+)`", r"<code>\1</code>", value)
    value = re.sub(r"\*\*([^*]+)\*\*", r"<strong>\1</strong>", value)
    value = re.sub(r"\*([^*]+)\*", r"<em>\1</em>", value)
    def render_link(match: re.Match[str]) -> str:
        target = match.group(2)
        if not re.match(r"(?:[a-z]+:|#)", target, re.IGNORECASE):
            target = "https://github.com/y-lebid/beacon-net/blob/v2.0.0rc1/" + normpath(
                "docs/" + target
            )
        return f'<a href="{escape(target, quote=True)}">{match.group(1)}</a>'

    return re.sub(r"\[([^\]]+)\]\(([^)]+)\)", render_link, value)


def render_markdown(markdown: str) -> str:
    output: list[str] = []
    paragraph: list[str] = []
    list_kind: str | None = None
    table_rows: list[list[str]] = []
    in_code = False
    code_lines: list[str] = []

    def flush_paragraph() -> None:
        if paragraph:
            output.append(f"<p>{inline_markup(' '.join(paragraph))}</p>")
            paragraph.clear()

    def close_list() -> None:
        nonlocal list_kind
        if list_kind:
            output.append(f"</{list_kind}>")
            list_kind = None

    def flush_table() -> None:
        nonlocal table_rows
        if not table_rows:
            return
        output.append("<table><thead><tr>")
        output.extend(f"<th>{inline_markup(cell)}</th>" for cell in table_rows[0])
        output.append("</tr></thead><tbody>")
        for row in table_rows[2:]:
            output.append("<tr>" + "".join(f"<td>{inline_markup(cell)}</td>" for cell in row) + "</tr>")
        output.append("</tbody></table>")
        table_rows = []

    for raw_line in markdown.splitlines():
        line = raw_line.strip()
        if line.startswith("```"):
            flush_paragraph()
            close_list()
            flush_table()
            if in_code:
                output.append(f"<pre><code>{escape(chr(10).join(code_lines))}</code></pre>")
                code_lines.clear()
            in_code = not in_code
            continue
        if in_code:
            code_lines.append(raw_line)
            continue
        if not line:
            flush_paragraph()
            close_list()
            flush_table()
            continue
        if line.startswith("|"):
            flush_paragraph()
            close_list()
            table_rows.append([cell.strip() for cell in line.strip("|").split("|")])
            continue
        if line.startswith("#"):
            flush_paragraph()
            close_list()
            flush_table()
            level = min(len(line) - len(line.lstrip("#")), 6)
            title = line[level:].strip()
            output.append(f"<h{level}>{inline_markup(title)}</h{level}>")
            continue
        if line.startswith("- "):
            flush_paragraph()
            flush_table()
            if list_kind != "ul":
                close_list()
                output.append("<ul>")
                list_kind = "ul"
            output.append(f"<li>{inline_markup(line[2:])}</li>")
            continue
        numbered = re.match(r"\d+\.\s+(.*)", line)
        if numbered:
            flush_paragraph()
            flush_table()
            if list_kind != "ol":
                close_list()
                output.append("<ol>")
                list_kind = "ol"
            output.append(f"<li>{inline_markup(numbered.group(1))}</li>")
            continue
        if line.startswith("> "):
            flush_paragraph()
            close_list()
            flush_table()
            output.append(f"<blockquote>{inline_markup(line[2:])}</blockquote>")
            continue
        image = re.fullmatch(r"!\[([^]]*)\]\(([^)]+)\)", line)
        if image:
            flush_paragraph()
            close_list()
            flush_table()
            image_path = (DOCS / image.group(2)).resolve()
            encoded = base64.b64encode(image_path.read_bytes()).decode("ascii")
            output.append(
                f'<figure><img src="data:image/png;base64,{encoded}" alt="{escape(image.group(1), quote=True)}"></figure>'
            )
            continue
        close_list()
        flush_table()
        paragraph.append(line)

    flush_paragraph()
    close_list()
    flush_table()
    return "\n".join(output)


def main() -> None:
    browser = find_browser()
    with tempfile.TemporaryDirectory(prefix="beacon-guides-") as temp_dir:
        temp = Path(temp_dir)
        for source_name, pdf_name, language in GUIDES:
            source = DOCS / source_name
            html_path = temp / f"{language}.html"
            pdf_path = DOCS / pdf_name
            body = render_markdown(source.read_text(encoding="utf-8"))
            html_path.write_text(
                """<!doctype html>
<html lang="LANG"><head><meta charset="utf-8"><style>
@page { size: A4; margin: 19mm 18mm 20mm; }
* { box-sizing: border-box; }
body { color: #20242b; font: 10.5pt/1.52 "Segoe UI", Arial, sans-serif; }
figure { margin: 6mm 0 2mm; page-break-inside: avoid; }
figure img { display: block; height: auto; max-width: 100%; }
h1 { color: #10151c; font-size: 28pt; line-height: 1.15; margin: 0 0 5mm; }
h2 { color: #d8890b; font-size: 18pt; margin: 0 0 5mm; }
h3 { color: #202b38; font-size: 13pt; margin: 8mm 0 2mm; }
h1 + h2 { margin-top: 0; }
p { margin: 0 0 3.5mm; }
strong { color: #10151c; }
ul, ol { padding-left: 7mm; margin: 1mm 0 4mm; }
li { margin: 1mm 0; }
blockquote { border-left: 3px solid #e99a12; color: #4b5563; margin: 4mm 0; padding: 2mm 4mm; }
code { background: #f1f3f5; border-radius: 2px; font: 9pt Consolas, monospace; padding: .5mm 1mm; }
pre { background: #111820; border-radius: 3px; color: #f4f6f8; padding: 4mm; white-space: pre-wrap; }
pre code { background: none; color: inherit; padding: 0; }
table { border-collapse: collapse; font-size: 9.5pt; margin: 3mm 0 5mm; width: 100%; }
th { background: #17212c; color: white; text-align: left; }
th, td { border: 1px solid #d5dbe1; padding: 2mm 2.5mm; vertical-align: top; }
tr { break-inside: avoid; }
a { color: #a96500; text-decoration: none; }
h1, h2, h3 { break-after: avoid; }
pre, blockquote, table { break-inside: avoid; }
@media print { body { print-color-adjust: exact; -webkit-print-color-adjust: exact; } }
</style></head><body>BODY</body></html>""".replace("LANG", language).replace("BODY", body),
                encoding="utf-8",
            )
            subprocess.run(
                [
                    browser,
                    "--headless",
                    "--disable-gpu",
                    "--no-pdf-header-footer",
                    f"--print-to-pdf={pdf_path}",
                    html_path.resolve().as_uri(),
                ],
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            print(f"Created {pdf_path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
