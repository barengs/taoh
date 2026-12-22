interface Props {
    error: {
        status: number;
        message: string;
    };
    onNavigateHome?: () => void;
}

export default function ErrorPage({ error, onNavigateHome }: Props) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center gap-6 bg-white px-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <main className="flex items-center gap-4 text-[#706f6c] dark:text-[#A1A09A]">
                <span className="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18] dark:border-[#fffaed2d] dark:text-[#EDEDEC]">
                    {error.status}
                </span>
                <p className="text-sm">{error.message}</p>
            </main>
            {onNavigateHome && (
                <button
                    type="button"
                    onClick={onNavigateHome}
                    className="cursor-pointer rounded-sm border border-[#e3e3e0] px-4 py-1.5 text-xs font-medium text-[#1b1b18] hover:bg-[#FDFDFC] dark:border-[#3E3E3A] dark:text-[#EDEDEC] dark:hover:bg-[#161615]"
                >
                    Back to Home
                </button>
            )}
        </div>
    );
}
