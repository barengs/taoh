const STREAM_LEFT = [
    'use taoh::prelude::*;',
    '#[taoh::model]',
    'pub struct Course {',
    '  pub id: u64,',
    '  pub title: String,',
    '}',
    'route.get("/api/app")',
    '  .middleware(auth)',
    'taoh::rbac::HasRoles',
    '#[config::section]',
    'fn database(env: &Env)',
    '  .apply_env(env)',
    'impl Plugin for Core',
    '  fn register(&self)',
    'taoh migrate --seed',
];

const STREAM_RIGHT = [
    'configureStore({',
    '  reducer: { app, rbac }',
    '})',
    'createAsyncThunk(',
    '  "app/bootstrap"',
    ')',
    '<Can permission="edit">',
    '  <Dashboard />',
    '</Can>',
    'tx.schema().create(',
    '  "permissions"',
    ').await?;',
    'Json(json!({ "ok": 1 }))',
    'taoh dev  // 120ms',
    'taoh build --release',
];

interface CodeToken {
    text: string;
    tone: 'white' | 'red' | 'rose' | 'muted';
}

const FEATURED_CODE: Array<{ line: number; active?: boolean; tokens: CodeToken[] }> = [
    {
        line: 1,
        tokens: [
            { text: 'use ', tone: 'red' },
            { text: 'taoh::', tone: 'white' },
            { text: '{Application, plugin, rbac};', tone: 'rose' },
        ],
    },
    {
        line: 2,
        tokens: [],
    },
    {
        line: 3,
        tokens: [
            { text: 'pub fn ', tone: 'red' },
            { text: 'configure', tone: 'white' },
            { text: '() -> ', tone: 'muted' },
            { text: 'ApplicationBuilder ', tone: 'rose' },
            { text: '{', tone: 'white' },
        ],
    },
    {
        line: 4,
        active: true,
        tokens: [
            { text: '  Application::', tone: 'white' },
            { text: 'configure', tone: 'red' },
            { text: '()', tone: 'white' },
        ],
    },
    {
        line: 5,
        tokens: [
            { text: '    .with_migrations(', tone: 'muted' },
            { text: 'migrations()', tone: 'white' },
            { text: ')', tone: 'muted' },
        ],
    },
    {
        line: 6,
        tokens: [
            { text: '    .with_plugin(', tone: 'muted' },
            { text: 'SystemInfoPlugin', tone: 'rose' },
            { text: ')', tone: 'muted' },
        ],
    },
    {
        line: 7,
        tokens: [
            { text: '    .with_routing(|', tone: 'muted' },
            { text: 'r', tone: 'white' },
            { text: ', _| r.web(routes))', tone: 'muted' },
        ],
    },
    {
        line: 8,
        tokens: [{ text: '}', tone: 'white' }],
    },
];

const TOKEN_CLASSES: Record<CodeToken['tone'], string> = {
    white: 'text-white font-medium',
    red: 'text-[#FF6B6B] font-semibold',
    rose: 'text-[#FECACA]',
    muted: 'text-white/60',
};

/**
 * TAOH hero artwork: a living red-and-white code composition inspired by Madura's
 * signature crimson-and-white stripes, combining drifting Rust/React code streams
 * with a floating highlighted Taoh code card.
 */
export function TaohArtwork() {
    return (
        <div
            aria-hidden="true"
            className="relative flex h-full w-full items-center justify-center overflow-hidden bg-[#9E141B] select-none"
        >
            {/* Base crimson-to-ruby radial field */}
            <div className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_30%_25%,#DC2626_0%,#A6151C_52%,#5C0B10_100%)]" />

            {/* Subtle horizontal red-and-white Madura stripe bands */}
            <div
                className="pointer-events-none absolute inset-0 opacity-[0.14]"
                style={{
                    backgroundImage:
                        'repeating-linear-gradient(180deg, #ffffff 0px, #ffffff 10px, transparent 10px, transparent 22px)',
                }}
            />

            {/* Top & bottom crisp Madura red-white stripe trim */}
            <div className="pointer-events-none absolute inset-x-0 top-0 z-10 flex h-2">
                <span className="flex-1 bg-white" />
                <span className="flex-1 bg-[#DC2626]" />
                <span className="flex-1 bg-white" />
                <span className="flex-1 bg-[#DC2626]" />
                <span className="flex-1 bg-white" />
                <span className="flex-1 bg-[#DC2626]" />
            </div>

            {/* Drifting background code streams (left & right columns) */}
            <div className="pointer-events-none absolute inset-0 grid grid-cols-2 gap-4 px-5 font-mono text-[10px] leading-5 tracking-tight">
                <div className="overflow-hidden opacity-35 transition-opacity duration-500 group-hover:opacity-55">
                    <div className="animate-taoh-scroll flex flex-col gap-1">
                        {[...STREAM_LEFT, ...STREAM_LEFT].map((line, index) => (
                            <div
                                key={`left-${index}`}
                                className={`truncate whitespace-pre ${index % 3 === 0 ? 'font-semibold text-white' : 'text-white/75'}`}
                            >
                                {line}
                            </div>
                        ))}
                    </div>
                </div>
                <div className="overflow-hidden opacity-30 transition-opacity duration-500 group-hover:opacity-50">
                    <div className="animate-taoh-scroll-slow flex flex-col gap-1 text-right">
                        {[...STREAM_RIGHT, ...STREAM_RIGHT].map((line, index) => (
                            <div
                                key={`right-${index}`}
                                className={`truncate whitespace-pre ${index % 4 === 0 ? 'font-semibold text-white' : 'text-white/70'}`}
                            >
                                {line}
                            </div>
                        ))}
                    </div>
                </div>
            </div>

            {/* Soft vignette to focus the central code card */}
            <div className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_50%_50%,transparent_28%,rgba(65,7,11,0.58)_100%)]" />

            {/* Floating syntax pills */}
            <span
                className="animate-taoh-float pointer-events-none absolute top-7 left-5 z-10 rounded-full border border-white/50 bg-white px-2.5 py-0.5 font-mono text-[10px] font-semibold text-[#B91C1C] shadow-sm transition-transform duration-500 group-hover:-translate-y-1"
                style={{ animationDelay: '0s' }}
            >
                #[taoh::model]
            </span>
            <span
                className="animate-taoh-float pointer-events-none absolute right-5 bottom-7 z-10 rounded-full border border-white/35 bg-[#7F1D1D]/90 px-2.5 py-0.5 font-mono text-[10px] font-medium text-white shadow-sm backdrop-blur-xs transition-transform duration-500 group-hover:translate-y-1"
                style={{ animationDelay: '1.6s' }}
            >
                &lt;Provider store=&#123;store&#125; /&gt;
            </span>

            {/* Central elevated TAOH code card */}
            <div className="relative z-10 mx-5 w-full max-w-[332px] overflow-hidden rounded-lg border border-white/30 bg-[#1B090B]/92 shadow-[0_18px_40px_rgba(45,4,8,0.55)] backdrop-blur-md transition-transform duration-500 group-hover:scale-[1.02]">
                {/* Crisp red-white striped micro-accent bar */}
                <div
                    className="h-1 w-full"
                    style={{
                        backgroundImage:
                            'repeating-linear-gradient(90deg, #DC2626 0px, #DC2626 16px, #FFFFFF 16px, #FFFFFF 32px)',
                    }}
                />

                {/* Window title bar */}
                <div className="flex items-center justify-between border-b border-white/12 px-3.5 py-2">
                    <div className="flex items-center gap-1.5">
                        <span className="h-2 w-2 rounded-full bg-[#EF4444]" />
                        <span className="h-2 w-2 rounded-full bg-white/85" />
                        <span className="h-2 w-2 rounded-full bg-[#EF4444]/60" />
                    </div>
                    <span className="font-mono text-[10px] font-medium tracking-wide text-white/80">src/app.rs</span>
                    <span className="rounded bg-white/12 px-1.5 py-0.5 font-mono text-[9px] font-semibold text-white">
                        TAOH
                    </span>
                </div>

                {/* Animated code body */}
                <div className="relative px-3.5 py-3 font-mono text-[11px] leading-[1.65]">
                    {FEATURED_CODE.map(({ line, active, tokens }) => (
                        <div
                            key={line}
                            className={`relative flex items-center gap-3 rounded-xs px-1 ${
                                active ? 'bg-white/10' : ''
                            }`}
                        >
                            {active && (
                                <span className="animate-taoh-scan pointer-events-none absolute inset-y-0 left-0 w-1/2 bg-gradient-to-r from-transparent via-[#EF4444]/35 to-transparent" />
                            )}
                            <span className="w-3 shrink-0 text-right text-[10px] text-white/35">{line}</span>
                            <code className="relative flex-1 whitespace-pre">
                                {tokens.length === 0
                                    ? '\u00A0'
                                    : tokens.map((token, idx) => (
                                          <span key={idx} className={TOKEN_CLASSES[token.tone]}>
                                              {token.text}
                                          </span>
                                      ))}
                                {active && (
                                    <span className="animate-taoh-cursor ml-0.5 inline-block h-3 w-1.5 translate-y-0.5 bg-white" />
                                )}
                            </code>
                        </div>
                    ))}
                </div>

                {/* Status footer */}
                <div className="flex items-center justify-between border-t border-white/10 bg-white/[0.04] px-3.5 py-1.5 font-mono text-[9.5px] text-white/75">
                    <span className="inline-flex items-center gap-1.5">
                        <span className="h-1.5 w-1.5 rounded-full bg-white shadow-[0_0_6px_#ffffff]" />
                        Rust + React + Redux
                    </span>
                    <span className="font-semibold text-[#FCA5A5]">Merah Putih</span>
                </div>
            </div>
        </div>
    );
}
