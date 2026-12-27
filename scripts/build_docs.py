#!/usr/bin/env python3
"""Build the docs site in docs/ from DOCS_MD in docs_content.py.

Generates one HTML page per topic group plus an index, a shared
stylesheet, and per-page table-of-contents sidebars.

Usage: python scripts/build_docs.py
Requires: pip install markdown
"""

import datetime
import os
import re
import subprocess
import sys
from pathlib import Path

import markdown

from docs_content import DOCS_MD

ROOT = Path(__file__).resolve().parent.parent
CARGO_TOML = ROOT / "Cargo.toml"
OUT_DIR = ROOT / "docs"
REPO_URL = "https://github.com/Ifaz2611/Relay-Web-Server"

PAGES = [
    {
        "file": "index.html",
        "title": "Overview",
        "sections": [1],
        "landing": True,
    },
    {
        "file": "getting-started.html",
        "title": "Getting Started",
        "sections": [2, 3, 4, 5, 15],
        "desc": "Tech stack, repository layout, configuration, startup flow, and how to build and run the server.",
    },
    {
        "file": "http.html",
        "title": "HTTP",
        "sections": [6, 10, 11],
        "desc": "Request parsing, response construction, and byte-range support.",
    },
    {
        "file": "handlers.html",
        "title": "Handlers",
        "sections": [7, 8, 9],
        "desc": "Routing table, static file serving and path traversal protection, and the echo endpoint.",
    },
    {
        "file": "internals.html",
        "title": "Internals",
        "sections": [12, 13, 14],
        "desc": "Core types, error handling, and the test suite.",
    },
    {
        "file": "security.html",
        "title": "Security & Development",
        "sections": [16, 17, 18],
        "desc": "Security considerations, known gaps, and where to extend the code.",
    },
]

CSS = """
:root {
  --bg: #ffffff;
  --bg-subtle: #f6f8fa;
  --bg-code: #f6f8fa;
  --fg: #1f2328;
  --muted: #57606a;
  --border: #d8dee4;
  --accent: #c2410c;
  --accent-soft: rgba(194, 65, 12, 0.08);
  --link: #c2410c;
  --pre-bg: #f6f8fa;
  --pre-border: #d8dee4;
  --shadow: 0 1px 2px rgba(31, 35, 40, 0.06);
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #0d1117;
    --bg-subtle: #161b22;
    --bg-code: #161b22;
    --fg: #e6edf3;
    --muted: #8b949e;
    --border: #30363d;
    --accent: #f0883e;
    --accent-soft: rgba(240, 136, 62, 0.12);
    --link: #f0883e;
    --pre-bg: #161b22;
    --pre-border: #30363d;
    --shadow: 0 1px 2px rgba(0, 0, 0, 0.4);
  }
}

* { box-sizing: border-box; }
html { scroll-behavior: smooth; }
body {
  margin: 0;
  background: var(--bg);
  color: var(--fg);
  font-family: ui-sans-serif, system-ui, -apple-system, "Segoe UI", Roboto,
    "Helvetica Neue", Arial, sans-serif;
  font-size: 16px;
  line-height: 1.65;
  -webkit-font-smoothing: antialiased;
}
::selection { background: var(--accent-soft); }
a { color: var(--link); text-decoration: none; }
a:hover { text-decoration: underline; }
:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
  border-radius: 2px;
}

/* ---------- Top bar ---------- */
.topbar {
  position: sticky;
  top: 0;
  z-index: 50;
  display: flex;
  align-items: center;
  gap: 0.625rem;
  height: 56px;
  padding: 0 1.25rem;
  background: var(--bg);
  border-bottom: 1px solid var(--border);
}
.topbar .mark { display: flex; align-items: center; }
.topbar .name {
  font-weight: 650;
  font-size: 0.95rem;
  letter-spacing: -0.01em;
  color: var(--fg);
}
.topbar .name:hover { text-decoration: none; }
.topbar .ver {
  font-size: 0.72rem;
  font-weight: 600;
  color: var(--muted);
  border: 1px solid var(--border);
  border-radius: 999px;
  padding: 0.1rem 0.5rem;
}
.topbar .spacer { flex: 1; }
.topbar .gh {
  display: flex;
  align-items: center;
  color: var(--muted);
  padding: 0.375rem;
  border-radius: 8px;
}
.topbar .gh:hover { color: var(--fg); background: var(--bg-subtle); text-decoration: none; }

/* ---------- Layout ---------- */
.layout {
  display: grid;
  grid-template-columns: 248px minmax(0, 1fr) 200px;
  max-width: 1240px;
  margin: 0 auto;
}

/* ---------- Sidebar ---------- */
.sidebar {
  position: sticky;
  top: 56px;
  align-self: start;
  height: calc(100vh - 56px);
  overflow-y: auto;
  padding: 1.75rem 1rem 2rem 1.5rem;
  border-right: 1px solid var(--border);
}
.sidebar nav { display: flex; flex-direction: column; gap: 0.125rem; }
.sidebar .nav-label {
  font-size: 0.7rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  padding: 0 0.625rem;
  margin-bottom: 0.5rem;
}
.sidebar a.navlink {
  display: block;
  padding: 0.4rem 0.625rem;
  border-radius: 7px;
  font-size: 0.875rem;
  color: var(--muted);
}
.sidebar a.navlink:hover {
  color: var(--fg);
  background: var(--bg-subtle);
  text-decoration: none;
}
.sidebar a.navlink.active {
  color: var(--accent);
  font-weight: 600;
  background: var(--accent-soft);
}
.sidebar .side-foot {
  margin-top: 2rem;
  padding: 0 0.625rem;
  font-size: 0.75rem;
  color: var(--muted);
  line-height: 1.6;
}
.sidebar .side-foot code {
  font-family: ui-monospace, "Cascadia Code", Consolas, monospace;
  font-size: 0.95em;
  background: var(--bg-code);
  border: 1px solid var(--border);
  border-radius: 4px;
  padding: 0 0.25em;
}

/* ---------- Content ---------- */
.content {
  min-width: 0;
  padding: 2.75rem 2.5rem 4rem;
}
article { max-width: 46rem; }
article > h1 {
  font-size: 2rem;
  font-weight: 700;
  letter-spacing: -0.02em;
  line-height: 1.2;
  margin: 0 0 0.5rem;
}
.lede {
  font-size: 1.05rem;
  color: var(--muted);
  margin: 0 0 2.25rem;
  max-width: 40rem;
}
article h2 {
  font-size: 1.375rem;
  font-weight: 650;
  letter-spacing: -0.01em;
  margin: 2.75rem 0 0.875rem;
  padding-top: 1.75rem;
  border-top: 1px solid var(--border);
}
article h2:first-of-type { border-top: none; padding-top: 0; margin-top: 2rem; }
article h3 {
  font-size: 1.05rem;
  font-weight: 600;
  margin: 1.75rem 0 0.5rem;
}
article p, article li { font-size: 0.9375rem; }
article ul, article ol { padding-left: 1.5rem; }
article li { margin: 0.3rem 0; }
article strong { font-weight: 600; }

code {
  font-family: ui-monospace, "Cascadia Code", Consolas, monospace;
  font-size: 0.85em;
  background: var(--bg-code);
  border: 1px solid var(--border);
  border-radius: 5px;
  padding: 0.1em 0.35em;
}
pre {
  background: var(--pre-bg);
  border: 1px solid var(--pre-border);
  border-radius: 10px;
  padding: 1rem 1.25rem;
  overflow-x: auto;
  font-size: 0.8125rem;
  line-height: 1.6;
  margin: 1.25rem 0;
}
pre code {
  background: none;
  border: none;
  padding: 0;
  font-size: inherit;
  color: var(--fg);
}

.table-wrap { overflow-x: auto; margin: 1.25rem 0; border: 1px solid var(--border); border-radius: 10px; }
table { border-collapse: collapse; width: 100%; font-size: 0.85rem; }
th, td { padding: 0.55rem 0.85rem; text-align: left; border-bottom: 1px solid var(--border); }
th { background: var(--bg-subtle); font-weight: 600; font-size: 0.8rem; }
tr:last-child td { border-bottom: none; }
td code, th code { font-size: 0.95em; }

blockquote {
  margin: 1.25rem 0;
  padding: 0.75rem 1.1rem;
  background: var(--bg-subtle);
  border-radius: 8px;
  color: var(--muted);
  font-size: 0.9rem;
}
blockquote p { margin: 0.25rem 0; }

/* ---------- Directory (index) ---------- */
.directory { margin-top: 3rem; }
.directory h2 {
  border: none;
  padding: 0;
  margin: 0 0 0.25rem;
  font-size: 1.375rem;
}
.directory .dir-sub { color: var(--muted); font-size: 0.9rem; margin: 0 0 1rem; }
.dir-list { border-top: 1px solid var(--border); }
.dir-item {
  display: flex;
  align-items: baseline;
  gap: 1rem;
  padding: 1rem 0.5rem;
  border-bottom: 1px solid var(--border);
  border-radius: 8px;
  color: var(--fg);
}
.dir-item:hover { background: var(--bg-subtle); text-decoration: none; }
.dir-item .dir-title { font-weight: 600; font-size: 0.95rem; white-space: nowrap; }
.dir-item .dir-desc { color: var(--muted); font-size: 0.875rem; }
.dir-item .dir-arrow {
  margin-left: auto;
  color: var(--muted);
  flex-shrink: 0;
  transform: translateY(1px);
}
.dir-item:hover .dir-arrow { color: var(--accent); }

/* ---------- Pager ---------- */
.pager {
  display: flex;
  gap: 1rem;
  margin-top: 3.5rem;
  padding-top: 1.75rem;
  border-top: 1px solid var(--border);
}
.pager a {
  flex: 1;
  display: block;
  padding: 0.875rem 1.1rem;
  border: 1px solid var(--border);
  border-radius: 10px;
  color: var(--fg);
}
.pager a:hover { border-color: var(--accent); text-decoration: none; background: var(--bg-subtle); }
.pager .dir { font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.07em; color: var(--muted); }
.pager .pg-title { font-weight: 600; font-size: 0.95rem; margin-top: 0.15rem; }
.pager .next { text-align: right; margin-left: auto; }

/* ---------- On this page ---------- */
.toc {
  position: sticky;
  top: 56px;
  align-self: start;
  height: calc(100vh - 56px);
  overflow-y: auto;
  padding: 2.75rem 1.25rem 2rem 0.5rem;
}
.toc .toc-label {
  font-size: 0.7rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin-bottom: 0.625rem;
}
.toc nav { display: flex; flex-direction: column; }
.toc a {
  display: block;
  font-size: 0.8rem;
  color: var(--muted);
  padding: 0.22rem 0;
  line-height: 1.45;
}
.toc a:hover { color: var(--fg); text-decoration: none; }
.toc a.lvl-3 { padding-left: 0.875rem; }

/* ---------- Responsive ---------- */
@media (max-width: 1080px) {
  .layout { grid-template-columns: 232px minmax(0, 1fr); }
  .toc { display: none; }
}
@media (max-width: 760px) {
  .layout { display: block; }
  .sidebar {
    position: static;
    height: auto;
    border-right: none;
    border-bottom: 1px solid var(--border);
    padding: 0.75rem 1rem;
  }
  .sidebar .nav-label, .sidebar .side-foot { display: none; }
  .sidebar nav {
    flex-direction: row;
    gap: 0.375rem;
    overflow-x: auto;
    padding-bottom: 0.25rem;
  }
  .sidebar a.navlink {
    white-space: nowrap;
    padding: 0.375rem 0.75rem;
    font-size: 0.85rem;
  }
  .sidebar a.navlink.active { background: var(--accent-soft); }
  .content { padding: 2rem 1.25rem 3rem; }
  article > h1 { font-size: 1.6rem; }
  .pager { flex-direction: column; }
  .pager .next { margin-left: 0; text-align: left; }
}
"""

MARK = """<svg width="22" height="22" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <circle cx="5" cy="12" r="2.2" stroke="var(--accent)" stroke-width="1.6"/>
  <circle cx="12" cy="6" r="2.2" stroke="var(--accent)" stroke-width="1.6"/>
  <circle cx="12" cy="18" r="2.2" stroke="var(--accent)" stroke-width="1.6"/>
  <circle cx="19" cy="12" r="2.2" stroke="var(--accent)" stroke-width="1.6"/>
  <path d="M6.8 10.9 10.2 7.4M6.8 13.1l3.4 3.5M13.8 7.4l3.4 3.5M13.8 16.6l3.4-3.5" stroke="var(--accent)" stroke-width="1.4"/>
</svg>"""

GH_ICON = """<svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
  <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8Z"/>
</svg>"""

ARROW = """<svg class="dir-arrow" width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 8h10M9 4l4 4-4 4"/></svg>"""


def get_version() -> str:
    match = re.search(r'^version\s*=\s*"([^"]+)"', CARGO_TOML.read_text(), re.M)
    return match.group(1) if match else "unknown"


def get_commit() -> str:
    sha = os.environ.get("GITHUB_SHA")
    if sha:
        return sha[:7]
    try:
        return subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"],
            capture_output=True, text=True, check=True,
        ).stdout.strip()
    except Exception:
        return "unknown"


def split_sections(text: str):
    """Split markdown into (number, title, body) per '## N. Title' heading.

    Fence-aware so '##' inside code blocks is not treated as a heading.
    Returns (preamble_lines, sections).
    """
    preamble, sections = [], []
    current = None
    in_fence = False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
        m = None if in_fence else re.match(r"^## (\d+)\.\s+(.+?)\s*$", line)
        if m:
            current = {"num": int(m.group(1)), "title": m.group(2), "lines": []}
            sections.append(current)
        elif current is None:
            preamble.append(line)
        else:
            current["lines"].append(line)
    return preamble, sections


def strip_heading_numbers(text: str) -> str:
    """Remove 'N.' / 'N.M' prefixes from markdown headings, outside code fences."""
    out, in_fence = [], False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
        if not in_fence:
            line = re.sub(r"^(#{1,6}\s+)\d{1,2}(\.\d{1,2})*\.?\s+", r"\1", line)
        out.append(line)
    return "\n".join(out)


def render_markdown(md_text: str):
    """Return (html, toc_tokens) for a markdown fragment."""
    md = markdown.Markdown(
        extensions=["tables", "fenced_code", "sane_lists", "toc"],
    )
    html = md.convert(md_text)
    html = html.replace("<table>", '<div class="table-wrap"><table>')
    html = html.replace("</table>", "</table></div>")
    return html, md.toc_tokens


def build_toc(tokens):
    items = []

    def walk(toks, depth):
        for t in toks:
            lvl = min(t["level"], 3)
            cls = "lvl-3" if lvl >= 3 else ""
            items.append(f'<a class="{cls}" href="#{t["id"]}">{t["name"]}</a>')
            walk(t.get("children", []), depth + 1)

    walk(tokens, 0)
    if len(items) < 2:
        return ""
    return (
        '<aside class="toc"><div class="toc-label">On this page</div>'
        f"<nav>{''.join(items)}</nav></aside>"
    )


def esc(text: str) -> str:
    return (
        text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def page_shell(title, body_html, toc_html, version, commit, generated,
               active_file, prev_page, next_page, lede="", directory=""):
    nav = "".join(
        f'<a class="navlink{" active" if p["file"] == active_file else ""}" '
        f'href="{p["file"]}">{esc(p["title"])}</a>'
        for p in PAGES
    )
    side_foot = (
        f'<div class="side-foot">Relay Web Server v{version}<br>'
        f"commit <code>{commit}</code> · generated {generated}</div>"
    )

    def pager_link(p, cls, label):
        if not p:
            return ""
        return (
            f'<a class="{cls}" href="{p["file"]}">'
            f'<span class="dir">{label}</span>'
            f'<div class="pg-title">{esc(p["title"])}</div></a>'
        )

    pager = ""
    if prev_page or next_page:
        pager = (
            '<nav class="pager">'
            + pager_link(prev_page, "", "Previous")
            + pager_link(next_page, "next", "Next")
            + "</nav>"
        )

    lede_html = f'<p class="lede">{lede}</p>' if lede else ""

    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(title)} — Relay Web Server Docs</title>
<link rel="stylesheet" href="assets/style.css">
</head>
<body>
<header class="topbar">
  <span class="mark">{MARK}</span>
  <a class="name" href="index.html">Relay Web Server</a>
  <span class="ver">v{version}</span>
  <span class="spacer"></span>
  <a class="gh" href="{REPO_URL}" aria-label="GitHub repository">{GH_ICON}</a>
</header>
<div class="layout">
  <aside class="sidebar">
    <div class="nav-label">Documentation</div>
    <nav>{nav}</nav>
    {side_foot}
  </aside>
  <main class="content">
    <article>
      <h1>{esc(title)}</h1>
      {lede_html}
      {body_html}
      {directory}
      {pager}
    </article>
  </main>
  {toc_html}
</div>
</body>
</html>
"""


def main() -> int:
    md_text = DOCS_MD
    preamble, sections = split_sections(md_text)
    by_num = {s["num"]: s for s in sections}

    missing = [n for p in PAGES for n in p["sections"] if n not in by_num]
    if missing:
        print(f"error: sections not found in docs_content.DOCS_MD: {missing}", file=sys.stderr)
        return 1

    version = get_version()
    commit = get_commit()
    generated = datetime.date.today().isoformat()

    assets = OUT_DIR / "assets"
    assets.mkdir(parents=True, exist_ok=True)
    (assets / "style.css").write_text(CSS.strip() + "\n", encoding="utf-8")

    # Index directory cards
    dir_items = "".join(
        f'<a class="dir-item" href="{p["file"]}">'
        f'<span class="dir-title">{esc(p["title"])}</span>'
        f'<span class="dir-desc">{esc(p["desc"])}</span>{ARROW}</a>'
        for p in PAGES if not p.get("landing")
    )
    directory = (
        '<section class="directory"><h2>Documentation</h2>'
        '<p class="dir-sub">Five guides covering the whole server, from first run to internals.</p>'
        f'<div class="dir-list">{dir_items}</div></section>'
    )

    for i, page in enumerate(PAGES):
        chunks = []
        for num in page["sections"]:
            sec = by_num[num]
            body = "\n".join(sec["lines"]).strip()
            if not page.get("landing"):
                body = f"## {sec['title']}\n\n{body}"
            chunks.append(body)
        md_body = strip_heading_numbers("\n\n".join(chunks))

        body_html, toc_tokens = render_markdown(md_body)
        toc_html = build_toc(toc_tokens)

        prev_page = PAGES[i - 1] if i > 0 else None
        next_page = PAGES[i + 1] if i + 1 < len(PAGES) else None

        lede = "" if page.get("landing") else (
            "Educational HTTP/1.1 server in Rust — no web framework, "
            "just the standard library."
        )
        if page.get("landing"):
            lede = ("A small, educational HTTP/1.1 server written in Rust. "
                    "No web framework — just the standard library, a custom "
                    "thread pool, and a hand-rolled HTTP parser.")

        html = page_shell(
            page["title"], body_html, toc_html, version, commit, generated,
            page["file"], prev_page, next_page,
            lede=lede,
            directory=directory if page.get("landing") else "",
        )
        out = OUT_DIR / page["file"]
        out.write_text(html, encoding="utf-8")
        print(f"Wrote {out.relative_to(ROOT)}")

    return 0


if __name__ == "__main__":
    sys.exit(main())
