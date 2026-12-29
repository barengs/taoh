#!/usr/bin/env node
/**
 * Zero-dependency static documentation site builder for https://barengs.github.io/taoh.
 * Reads all official user guides directly from `starter/docs/*.md` (single source of truth)
 * and outputs a fast, searchable static site to `docs-site/dist/`.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');
const DOCS_DIR = path.join(ROOT, 'starter', 'docs');
const DIST_DIR = path.join(__dirname, 'dist');
const CUSTOM_CNAME = (process.env.TAOH_DOCS_CNAME || '').trim();
const SITE_URL = (
    process.env.TAOH_DOCS_URL ||
    (CUSTOM_CNAME ? `https://${CUSTOM_CNAME}` : 'https://barengs.github.io/taoh')
).replace(/\/+$/, '');
const derivedBasePath = (() => {
    if (CUSTOM_CNAME) return '';
    try {
        return new URL(SITE_URL).pathname.replace(/\/+$/, '');
    } catch {
        return '';
    }
})();
const BASE_PATH = (process.env.TAOH_DOCS_BASE ?? derivedBasePath).replace(/\/+$/, '');

const NAV_GROUPS = [
    {
        title: 'Prologue',
        items: [
            { slug: 'documentation', label: 'Overview' },
            { slug: 'changelog', label: 'Release Notes & Changelog' },
        ],
    },
    {
        title: 'Getting Started',
        items: [
            { slug: 'installation', label: 'Installation & Upgrade' },
            { slug: 'development', label: 'Development Workflow' },
            { slug: 'configuration', label: 'Configuration' },
            { slug: 'structure', label: 'Directory Structure' },
            { slug: 'deployment', label: 'Deployment' },
        ],
    },
    {
        title: 'Architecture & Basics',
        items: [
            { slug: 'architecture', label: 'Architecture & Lifecycle' },
            { slug: 'routing', label: 'Routing & Validation' },
        ],
    },
    {
        title: 'Frontend',
        items: [{ slug: 'frontend', label: 'React, Redux & Vite Plus' }],
    },
    {
        title: 'Database & Security',
        items: [
            { slug: 'database', label: 'Database & ORM Models' },
            { slug: 'security', label: 'Auth, Policies & Security' },
            { slug: 'rbac', label: 'Roles & Permissions (RBAC)' },
        ],
    },
    {
        title: 'Digging Deeper',
        items: [
            { slug: 'digging-deeper', label: 'Console, Queues & Events' },
            { slug: 'plugins', label: 'Plugin Development' },
            { slug: 'testing', label: 'Testing' },
        ],
    },
];

const FLAT_NAV = NAV_GROUPS.flatMap((g) => g.items);

function escapeHtml(text) {
    return text
        .replaceAll('&', '&amp;')
        .replaceAll('<', '&lt;')
        .replaceAll('>', '&gt;')
        .replaceAll('"', '&quot;');
}

function slugify(text) {
    return text
        .toLowerCase()
        .replace(/<[^>]+>/g, '')
        .replace(/[^a-z0-9\s-]/g, '')
        .trim()
        .replace(/\s+/g, '-');
}

function rewriteLink(href) {
    if (/^(https?:|mailto:|#)/.test(href)) {
        return href;
    }
    const [filePart, hash] = href.split('#');
    if (filePart.endsWith('.md')) {
        const slug = path.basename(filePart, '.md');
        const target = slug === 'documentation' ? `${BASE_PATH}/` : `${BASE_PATH}/${slug}/`;
        return hash ? `${target}#${hash}` : target;
    }
    return href;
}

function renderInline(raw) {
    const tokens = [];
    let text = raw.replace(/`([^`]+)`/g, (_, code) => {
        const id = `\x00CODE${tokens.length}\x00`;
        tokens.push(`<code>${escapeHtml(code)}</code>`);
        return id;
    });

    text = escapeHtml(text);
    text = text.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_, label, href) => {
        const resolved = rewriteLink(href);
        const external = /^https?:/.test(resolved) ? ' target="_blank" rel="noreferrer"' : '';
        return `<a href="${escapeHtml(resolved)}"${external}>${label}</a>`;
    });
    text = text.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
    text = text.replace(/\*([^*]+)\*/g, '<em>$1</em>');

    for (let i = 0; i < tokens.length; i += 1) {
        text = text.replace(`\x00CODE${i}\x00`, tokens[i]);
    }
    return text;
}

function renderMarkdown(md) {
    const lines = md.replace(/\r\n/g, '\n').split('\n');
    const out = [];
    const toc = [];
    let i = 0;
    let pageTitle = 'Taoh Documentation';

    while (i < lines.length) {
        const line = lines[i];

        // Skip explicit <a name="..."></a> anchors (headings carry IDs directly)
        const anchorMatch = line.trim().match(/^<a\s+name="([^"]+)"><\/a>$/);
        if (anchorMatch) {
            out.push(`<span id="${escapeHtml(anchorMatch[1])}" class="anchor-target"></span>`);
            i += 1;
            continue;
        }

        // Fenced code blocks
        const fence = line.match(/^```([\w+-]*)\s*$/);
        if (fence) {
            const lang = fence[1] || 'text';
            const codeLines = [];
            i += 1;
            while (i < lines.length && !lines[i].startsWith('```')) {
                codeLines.push(lines[i]);
                i += 1;
            }
            i += 1;
            out.push(
                `<div class="code-block"><div class="code-header"><span>${escapeHtml(lang)}</span><button type="button" class="copy-btn" data-copy>Copy</button></div><pre><code class="language-${escapeHtml(lang)}">${escapeHtml(codeLines.join('\n'))}</code></pre></div>`,
            );
            continue;
        }

        // Headings
        const heading = line.match(/^(#{1,4})\s+(.+)$/);
        if (heading) {
            const level = heading[1].length;
            const text = heading[2].trim();
            const id = slugify(text);
            if (level === 1 && pageTitle === 'Taoh Documentation') {
                pageTitle = text;
            }
            if (level === 2 || level === 3) {
                toc.push({ level, id, text });
            }
            out.push(`<h${level} id="${id}">${renderInline(text)}</h${level}>`);
            i += 1;
            continue;
        }

        // Horizontal rule
        if (/^---+\s*$/.test(line)) {
            out.push('<hr>');
            i += 1;
            continue;
        }

        // Blockquotes & GitHub Alerts [!NOTE], [!TIP], [!WARNING], [!IMPORTANT]
        if (line.startsWith('>')) {
            const quoteLines = [];
            while (i < lines.length && lines[i].startsWith('>')) {
                quoteLines.push(lines[i].replace(/^>\s?/, ''));
                i += 1;
            }
            const alert = quoteLines[0]?.match(/^\[!(NOTE|TIP|WARNING|IMPORTANT|CAUTION)\]$/i);
            if (alert) {
                const kind = alert[1].toLowerCase();
                const body = quoteLines.slice(1).map(renderInline).join('<br>');
                out.push(
                    `<div class="callout callout-${kind}"><div class="callout-title">${kind.toUpperCase()}</div><p>${body}</p></div>`,
                );
            } else {
                out.push(`<blockquote><p>${quoteLines.map(renderInline).join('<br>')}</p></blockquote>`);
            }
            continue;
        }

        // Markdown tables
        if (line.includes('|') && i + 1 < lines.length && /^\s*\|?[\s:-]+\|[\s|:-]+$/.test(lines[i + 1])) {
            const parseRow = (row) =>
                row
                    .trim()
                    .replace(/^\||\|$/g, '')
                    .split('|')
                    .map((cell) => cell.trim());
            const headers = parseRow(line);
            i += 2;
            const rows = [];
            while (i < lines.length && lines[i].includes('|') && lines[i].trim() !== '') {
                rows.push(parseRow(lines[i]));
                i += 1;
            }
            const thead = `<thead><tr>${headers.map((h) => `<th>${renderInline(h)}</th>`).join('')}</tr></thead>`;
            const tbody = `<tbody>${rows.map((r) => `<tr>${r.map((c) => `<td>${renderInline(c)}</td>`).join('')}</tr>`).join('')}</tbody>`;
            out.push(`<div class="table-wrap"><table>${thead}${tbody}</table></div>`);
            continue;
        }

        // Unordered lists
        if (/^\s*[-*]\s+/.test(line)) {
            const items = [];
            while (i < lines.length && /^\s*[-*]\s+/.test(lines[i])) {
                items.push(`<li>${renderInline(lines[i].replace(/^\s*[-*]\s+/, ''))}</li>`);
                i += 1;
            }
            out.push(`<ul>${items.join('')}</ul>`);
            continue;
        }

        // Ordered lists
        if (/^\s*\d+\.\s+/.test(line)) {
            const items = [];
            while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i])) {
                items.push(`<li>${renderInline(lines[i].replace(/^\s*\d+\.\s+/, ''))}</li>`);
                i += 1;
            }
            out.push(`<ol>${items.join('')}</ol>`);
            continue;
        }

        // Blank lines
        if (line.trim() === '') {
            i += 1;
            continue;
        }

        // Paragraph
        const para = [];
        while (
            i < lines.length &&
            lines[i].trim() !== '' &&
            !lines[i].startsWith('#') &&
            !lines[i].startsWith('```') &&
            !lines[i].startsWith('>') &&
            !/^\s*[-*]\s+/.test(lines[i]) &&
            !/^\s*\d+\.\s+/.test(lines[i]) &&
            !/^<a\s+name=/.test(lines[i].trim())
        ) {
            para.push(lines[i]);
            i += 1;
        }
        out.push(`<p>${renderInline(para.join(' '))}</p>`);
    }

    return {
        title: pageTitle,
        html: out.join('\n'),
        toc,
        plainText: md
            .replace(/```[\s\S]*?```/g, ' ')
            .replace(/[#>*`[\]()_-]/g, ' ')
            .replace(/\s+/g, ' ')
            .trim(),
    };
}

function renderLayout({ slug, title, html, toc, prev, next }) {
    const sidebarHtml = NAV_GROUPS.map(
        (group) => `
        <div class="nav-group">
            <div class="nav-group-title">${escapeHtml(group.title)}</div>
            <ul>
                ${group.items
                    .map((item) => {
                        const href = item.slug === 'documentation' ? `${BASE_PATH}/` : `${BASE_PATH}/${item.slug}/`;
                        const active = item.slug === slug ? ' class="active"' : '';
                        return `<li><a href="${href}"${active}>${escapeHtml(item.label)}</a></li>`;
                    })
                    .join('')}
            </ul>
        </div>`,
    ).join('');

    const tocHtml =
        toc.length > 0
            ? `<aside class="toc"><div class="toc-title">On this page</div><ul>${toc
                  .map(
                      (item) =>
                          `<li class="toc-l${item.level}"><a href="#${item.id}">${escapeHtml(item.text)}</a></li>`,
                  )
                  .join('')}</ul></aside>`
            : '';

    const pagerHtml = `<nav class="pager">${
        prev
            ? `<a class="pager-link" href="${prev.slug === 'documentation' ? `${BASE_PATH}/` : `${BASE_PATH}/${prev.slug}/`}"><span>← Sebelumnya</span><strong>${escapeHtml(prev.label)}</strong></a>`
            : '<span></span>'
    }${
        next
            ? `<a class="pager-link pager-next" href="${next.slug === 'documentation' ? `${BASE_PATH}/` : `${BASE_PATH}/${next.slug}/`}"><span>Selanjutnya →</span><strong>${escapeHtml(next.label)}</strong></a>`
            : '<span></span>'
    }</nav>`;

    const canonical = slug === 'documentation' ? `${SITE_URL}/` : `${SITE_URL}/${slug}/`;

    return `<!doctype html>
<html lang="id">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>${escapeHtml(title)} — Taoh Framework Docs</title>
    <meta name="description" content="Dokumentasi resmi Taoh Framework — full-stack Rust + React + Redux + Tailwind CSS v4 + Vite Plus.">
    <link rel="canonical" href="${escapeHtml(canonical)}">
    <link rel="icon" type="image/x-icon" href="${BASE_PATH}/favicon.ico">
    <link rel="stylesheet" href="${BASE_PATH}/assets/docs.css">
</head>
<body>
    <div class="madura-stripe"></div>
    <header class="topbar">
        <div class="topbar-inner">
            <a class="brand" href="${BASE_PATH}/">
                <img src="${BASE_PATH}/assets/taoh-logo.png" alt="TAOH">
                <span class="brand-badge">DOCS</span>
            </a>
            <div class="search-wrap">
                <input id="doc-search" type="search" placeholder="Cari dokumentasi (mis. rbac, migrate, plugin)..." autocomplete="off">
                <div id="search-results" class="search-results" hidden></div>
            </div>
            <div class="topbar-actions">
                <a href="https://github.com/barengs/taoh" target="_blank" rel="noreferrer">GitHub</a>
                <button id="theme-toggle" type="button" aria-label="Toggle theme">◐</button>
            </div>
        </div>
    </header>

    <div class="shell">
        <aside class="sidebar">${sidebarHtml}</aside>
        <main class="content">
            <article class="prose">
                ${html}
            </article>
            ${pagerHtml}
        </main>
        ${tocHtml}
    </div>

    <script>
        window.__TAOH_DOCS_BASE__ = ${JSON.stringify(BASE_PATH)};
    </script>
    <script src="${BASE_PATH}/assets/docs.js" defer></script>
</body>
</html>`;
}

const CSS = `:root {
    --bg: #fdfdfc;
    --surface: #ffffff;
    --border: #e5e5e2;
    --text: #1b1b18;
    --muted: #686762;
    --accent: #dc2626;
    --accent-soft: rgba(220, 38, 38, 0.08);
    --code-bg: #181012;
    --code-text: #f8fafc;
}
html.dark {
    --bg: #0b0b0c;
    --surface: #141416;
    --border: #2a2a2e;
    --text: #ededec;
    --muted: #a1a1aa;
    --accent: #ef4444;
    --accent-soft: rgba(239, 68, 68, 0.14);
}
* { box-sizing: border-box; }
body { margin: 0; font-family: system-ui, -apple-system, sans-serif; background: var(--bg); color: var(--text); line-height: 1.65; }
.madura-stripe { height: 4px; background: repeating-linear-gradient(90deg, #dc2626 0 24px, #ffffff 24px 48px); }
.topbar { position: sticky; top: 0; z-index: 30; background: var(--surface); border-bottom: 1px solid var(--border); }
.topbar-inner { max-width: 1400px; margin: 0 auto; padding: 0.75rem 1.5rem; display: flex; align-items: center; gap: 1.5rem; justify-content: space-between; }
.brand { display: inline-flex; align-items: center; gap: 0.6rem; text-decoration: none; color: inherit; }
.brand img { height: 30px; width: auto; background: #fff; padding: 2px 6px; border-radius: 6px; }
.brand-badge { font-size: 11px; font-weight: 700; letter-spacing: 0.08em; padding: 2px 7px; border-radius: 4px; background: var(--accent-soft); color: var(--accent); }
.search-wrap { position: relative; flex: 1; max-width: 420px; }
#doc-search { width: 100%; padding: 0.45rem 0.75rem; border: 1px solid var(--border); border-radius: 6px; background: var(--bg); color: var(--text); font-size: 13px; }
.search-results { position: absolute; top: calc(100% + 6px); left: 0; right: 0; background: var(--surface); border: 1px solid var(--border); border-radius: 8px; box-shadow: 0 12px 32px rgba(0,0,0,0.14); max-height: 320px; overflow: auto; z-index: 40; }
.search-results a { display: block; padding: 0.6rem 0.85rem; text-decoration: none; color: var(--text); border-bottom: 1px solid var(--border); font-size: 13px; }
.search-results a:hover { background: var(--accent-soft); }
.search-results small { display: block; color: var(--muted); font-size: 11px; margin-top: 2px; }
.topbar-actions { display: flex; align-items: center; gap: 0.85rem; font-size: 13px; }
.topbar-actions a { color: var(--muted); text-decoration: none; font-weight: 500; }
.topbar-actions a:hover { color: var(--accent); }
#theme-toggle { cursor: pointer; border: 1px solid var(--border); background: var(--bg); color: var(--text); border-radius: 6px; padding: 0.25rem 0.55rem; }
.shell { max-width: 1400px; margin: 0 auto; display: grid; grid-template-columns: 250px minmax(0, 1fr) 220px; gap: 2rem; padding: 2rem 1.5rem; }
.sidebar { position: sticky; top: 4.5rem; align-self: start; max-height: calc(100vh - 5.5rem); overflow-y: auto; }
.nav-group { margin-bottom: 1.25rem; }
.nav-group-title { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); margin-bottom: 0.4rem; }
.sidebar ul { list-style: none; margin: 0; padding: 0; }
.sidebar li a { display: block; padding: 0.3rem 0.6rem; font-size: 13.5px; color: var(--muted); text-decoration: none; border-radius: 5px; }
.sidebar li a:hover { color: var(--text); background: var(--accent-soft); }
.sidebar li a.active { color: var(--accent); background: var(--accent-soft); font-weight: 600; }
.prose h1 { font-size: 2rem; margin-top: 0; letter-spacing: -0.02em; }
.prose h2 { margin-top: 2.2rem; padding-bottom: 0.35rem; border-bottom: 1px solid var(--border); font-size: 1.35rem; }
.prose h3 { margin-top: 1.6rem; font-size: 1.1rem; }
.prose a { color: var(--accent); text-underline-offset: 3px; }
.prose code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 0.87em; padding: 0.12rem 0.35rem; border-radius: 4px; background: var(--accent-soft); color: var(--accent); }
.code-block { margin: 1.2rem 0; border-radius: 8px; overflow: hidden; background: var(--code-bg); color: var(--code-text); border: 1px solid #2f171a; }
.code-header { display: flex; justify-content: space-between; align-items: center; padding: 0.35rem 0.85rem; font-size: 11px; color: #fca5a5; border-bottom: 1px solid rgba(255,255,255,0.08); font-family: ui-monospace, monospace; }
.copy-btn { cursor: pointer; background: rgba(255,255,255,0.1); color: #fff; border: 0; border-radius: 4px; padding: 2px 8px; font-size: 11px; }
.code-block pre { margin: 0; padding: 0.9rem 1rem; overflow-x: auto; font-size: 13px; line-height: 1.55; }
.code-block pre code { background: none; color: inherit; padding: 0; }
.callout { margin: 1.2rem 0; padding: 0.85rem 1rem; border-radius: 8px; border-left: 4px solid var(--accent); background: var(--accent-soft); }
.callout-title { font-size: 11px; font-weight: 700; letter-spacing: 0.08em; margin-bottom: 0.25rem; color: var(--accent); }
.callout p { margin: 0; font-size: 14px; }
.table-wrap { overflow-x: auto; margin: 1.2rem 0; }
table { width: 100%; border-collapse: collapse; font-size: 13.5px; }
th, td { text-align: left; padding: 0.55rem 0.75rem; border-bottom: 1px solid var(--border); }
th { font-weight: 600; background: var(--surface); }
.toc { position: sticky; top: 4.5rem; align-self: start; font-size: 12.5px; }
.toc-title { font-weight: 700; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--muted); margin-bottom: 0.5rem; }
.toc ul { list-style: none; padding: 0; margin: 0; border-left: 1px solid var(--border); }
.toc li a { display: block; padding: 0.22rem 0.75rem; color: var(--muted); text-decoration: none; }
.toc li.toc-l3 a { padding-left: 1.4rem; }
.toc li a:hover { color: var(--accent); }
.pager { margin-top: 3rem; padding-top: 1.5rem; border-top: 1px solid var(--border); display: flex; justify-content: space-between; gap: 1rem; }
.pager-link { display: flex; flex-direction: column; padding: 0.75rem 1rem; border: 1px solid var(--border); border-radius: 8px; text-decoration: none; color: var(--text); min-width: 180px; }
.pager-link span { font-size: 11.5px; color: var(--muted); }
.pager-link:hover { border-color: var(--accent); }
.pager-next { text-align: right; }
@media (max-width: 1080px) { .shell { grid-template-columns: 220px minmax(0, 1fr); } .toc { display: none; } }
@media (max-width: 760px) { .shell { grid-template-columns: 1fr; } .sidebar { position: static; max-height: none; } }`;

const JS = `(() => {
    const root = document.documentElement;
    if (localStorage.getItem('taoh-docs-theme') === 'dark') root.classList.add('dark');
    document.getElementById('theme-toggle')?.addEventListener('click', () => {
        const dark = root.classList.toggle('dark');
        localStorage.setItem('taoh-docs-theme', dark ? 'dark' : 'light');
    });
    document.querySelectorAll('[data-copy]').forEach((btn) => {
        btn.addEventListener('click', () => {
            const code = btn.closest('.code-block')?.querySelector('pre code')?.textContent || '';
            navigator.clipboard?.writeText(code).then(() => {
                btn.textContent = 'Copied!';
                setTimeout(() => { btn.textContent = 'Copy'; }, 1400);
            });
        });
    });
    const input = document.getElementById('doc-search');
    const panel = document.getElementById('search-results');
    if (!input || !panel) return;
    let index = null;
    async function loadIndex() {
        if (index) return index;
        const base = window.__TAOH_DOCS_BASE__ || '';
        const res = await fetch(base + '/search-index.json');
        index = await res.json();
        return index;
    }
    input.addEventListener('input', async () => {
        const q = input.value.trim().toLowerCase();
        if (q.length < 2) { panel.hidden = true; panel.innerHTML = ''; return; }
        const items = await loadIndex();
        const matches = items.filter((item) => item.title.toLowerCase().includes(q) || item.text.toLowerCase().includes(q)).slice(0, 8);
        if (matches.length === 0) {
            panel.innerHTML = '<div style="padding:0.75rem;font-size:13px;color:var(--muted)">Tidak ditemukan.</div>';
        } else {
            panel.innerHTML = matches.map((m) => {
                const pos = m.text.toLowerCase().indexOf(q);
                const snippet = pos >= 0 ? m.text.slice(Math.max(0, pos - 40), pos + 90) : m.text.slice(0, 110);
                return '<a href="' + m.url + '"><strong>' + m.title + '</strong><small>' + snippet.replace(/</g, '&lt;') + '...</small></a>';
            }).join('');
        }
        panel.hidden = false;
    });
    document.addEventListener('click', (e) => {
        if (!panel.contains(e.target) && e.target !== input) panel.hidden = true;
    });
})();`;

function build() {
    fs.rmSync(DIST_DIR, { recursive: true, force: true });
    fs.mkdirSync(path.join(DIST_DIR, 'assets'), { recursive: true });

    fs.writeFileSync(path.join(DIST_DIR, 'assets', 'docs.css'), CSS);
    fs.writeFileSync(path.join(DIST_DIR, 'assets', 'docs.js'), JS);
    fs.copyFileSync(path.join(ROOT, 'starter', 'resources', 'images', 'taoh-logo.png'), path.join(DIST_DIR, 'assets', 'taoh-logo.png'));
    fs.copyFileSync(path.join(ROOT, 'starter', 'public', 'favicon.ico'), path.join(DIST_DIR, 'favicon.ico'));
    fs.writeFileSync(path.join(DIST_DIR, '.nojekyll'), '');
    if (CUSTOM_CNAME) {
        fs.writeFileSync(path.join(DIST_DIR, 'CNAME'), `${CUSTOM_CNAME}\n`);
    }

    const searchIndex = [];

    for (let idx = 0; idx < FLAT_NAV.length; idx += 1) {
        const item = FLAT_NAV[idx];
        const mdPath = path.join(DOCS_DIR, `${item.slug}.md`);
        if (!fs.existsSync(mdPath)) {
            throw new Error(`Missing documentation source: ${mdPath}`);
        }
        const md = fs.readFileSync(mdPath, 'utf8');
        const rendered = renderMarkdown(md);
        const pageHtml = renderLayout({
            slug: item.slug,
            title: rendered.title,
            html: rendered.html,
            toc: rendered.toc,
            prev: FLAT_NAV[idx - 1] || null,
            next: FLAT_NAV[idx + 1] || null,
        });

        if (item.slug === 'documentation') {
            fs.writeFileSync(path.join(DIST_DIR, 'index.html'), pageHtml);
        } else {
            const pageDir = path.join(DIST_DIR, item.slug);
            fs.mkdirSync(pageDir, { recursive: true });
            fs.writeFileSync(path.join(pageDir, 'index.html'), pageHtml);
        }

        searchIndex.push({
            slug: item.slug,
            title: rendered.title,
            url: item.slug === 'documentation' ? `${BASE_PATH}/` : `${BASE_PATH}/${item.slug}/`,
            text: rendered.plainText.slice(0, 6000),
        });
    }

    fs.writeFileSync(path.join(DIST_DIR, 'search-index.json'), JSON.stringify(searchIndex));
    console.log(`Built ${FLAT_NAV.length} Taoh documentation pages into ${DIST_DIR}`);
}

build();
