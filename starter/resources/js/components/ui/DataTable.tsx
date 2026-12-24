import { useMemo, useState, type ReactNode } from 'react';

export interface DataTableColumn<T> {
    key: string;
    header: string;
    render: (row: T) => ReactNode;
}

interface DataTableProps<T> {
    rows: T[];
    columns: DataTableColumn<T>[];
    getRowKey: (row: T) => string | number;
    searchPlaceholder?: string;
    searchFilter?: (row: T, query: string) => boolean;
    emptyText?: string;
}

export function DataTable<T>({
    rows,
    columns,
    getRowKey,
    searchPlaceholder = 'Cari...',
    searchFilter,
    emptyText = 'Belum ada data.',
}: DataTableProps<T>) {
    const [query, setQuery] = useState('');

    const filtered = useMemo(() => {
        const trimmed = query.trim().toLowerCase();
        if (!trimmed || !searchFilter) {
            return rows;
        }
        return rows.filter((row) => searchFilter(row, trimmed));
    }, [rows, query, searchFilter]);

    return (
        <div className="space-y-3">
            {searchFilter && (
                <input
                    type="search"
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder={searchPlaceholder}
                    className="w-full max-w-xs rounded-sm border border-[#e3e3e0] bg-white px-3 py-1.5 text-xs outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                />
            )}
            <div className="overflow-x-auto rounded-md border border-[#e3e3e0] dark:border-[#3E3A3A]">
                <table className="w-full text-left text-xs">
                    <thead className="border-b border-[#e3e3e0] bg-[#FDFDFC] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]">
                        <tr>
                            {columns.map((col) => (
                                <th
                                    key={col.key}
                                    className="px-3.5 py-2.5 font-semibold text-[#706f6c] dark:text-[#A1A09A]"
                                >
                                    {col.header}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3A3A]">
                        {filtered.length === 0 ? (
                            <tr>
                                <td colSpan={columns.length} className="px-3.5 py-6 text-center text-[#706f6c]">
                                    {emptyText}
                                </td>
                            </tr>
                        ) : (
                            filtered.map((row) => (
                                <tr key={getRowKey(row)} className="bg-white dark:bg-[#161615]">
                                    {columns.map((col) => (
                                        <td key={col.key} className="px-3.5 py-2.5 align-middle">
                                            {col.render(row)}
                                        </td>
                                    ))}
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>
        </div>
    );
}
