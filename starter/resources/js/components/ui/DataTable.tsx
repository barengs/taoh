import {
    columnFilteringFeature,
    createFilteredRowModel,
    createPaginatedRowModel,
    createSortedRowModel,
    filterFns,
    flexRender,
    globalFilteringFeature,
    rowPaginationFeature,
    rowSortingFeature,
    sortFns,
    tableFeatures,
    useTable,
    type ColumnDef,
    type RowData,
    type SortingState,
} from '@tanstack/react-table';
import { useState } from 'react';

export const dataTableFeatures = tableFeatures({
    columnFilteringFeature,
    globalFilteringFeature,
    rowSortingFeature,
    rowPaginationFeature,
    filteredRowModel: createFilteredRowModel(),
    sortedRowModel: createSortedRowModel(),
    paginatedRowModel: createPaginatedRowModel(),
    filterFns,
    sortFns,
});

export type DataTableFeatures = typeof dataTableFeatures;
export type DataTableColumnDef<TData extends RowData, TValue = unknown> = ColumnDef<DataTableFeatures, TData, TValue>;

interface DataTableProps<TData extends RowData> {
    data: TData[];
    columns: DataTableColumnDef<TData>[];
    searchable?: boolean;
    searchPlaceholder?: string;
    pageSize?: number;
    emptyText?: string;
}

/**
 * Default Taoh UI table powered by `@tanstack/react-table` v9 with sorting,
 * global search filtering, and pagination out of the box.
 */
export function DataTable<TData extends RowData>({
    data,
    columns,
    searchable = true,
    searchPlaceholder = 'Cari...',
    pageSize = 10,
    emptyText = 'Belum ada data.',
}: DataTableProps<TData>) {
    const [sorting, setSorting] = useState<SortingState>([]);
    const [globalFilter, setGlobalFilter] = useState('');

    const table = useTable({
        features: dataTableFeatures,
        data,
        columns,
        state: {
            sorting,
            globalFilter,
        },
        initialState: {
            pagination: {
                pageIndex: 0,
                pageSize,
            },
        },
        onSortingChange: setSorting,
        onGlobalFilterChange: setGlobalFilter,
    });

    const rows = table.getRowModel().rows;
    const pageCount = table.getPageCount();

    return (
        <div className="space-y-3">
            {searchable && (
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <input
                        type="search"
                        value={globalFilter}
                        onChange={(e) => setGlobalFilter(e.target.value)}
                        placeholder={searchPlaceholder}
                        className="w-full max-w-xs rounded-sm border border-[#e3e3e0] bg-white px-3 py-1.5 text-xs outline-none focus:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]"
                    />
                    <span className="text-[11px] text-[#706f6c] dark:text-[#A1A09A]">
                        {table.getFilteredRowModel().rows.length} data
                    </span>
                </div>
            )}

            <div className="overflow-x-auto rounded-md border border-[#e3e3e0] dark:border-[#3E3A3A]">
                <table className="w-full text-left text-xs">
                    <thead className="border-b border-[#e3e3e0] bg-[#FDFDFC] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]">
                        {table.getHeaderGroups().map((headerGroup) => (
                            <tr key={headerGroup.id}>
                                {headerGroup.headers.map((header) => {
                                    const canSort = header.column.getCanSort();
                                    const sorted = header.column.getIsSorted();
                                    return (
                                        <th
                                            key={header.id}
                                            className="px-3.5 py-2.5 font-semibold text-[#706f6c] dark:text-[#A1A09A]"
                                        >
                                            {header.isPlaceholder ? null : canSort ? (
                                                <button
                                                    type="button"
                                                    onClick={header.column.getToggleSortingHandler()}
                                                    className="inline-flex cursor-pointer items-center gap-1 hover:text-black dark:hover:text-white"
                                                >
                                                    {flexRender(header.column.columnDef.header, header.getContext())}
                                                    <span className="text-[10px]">
                                                        {sorted === 'asc' ? '↑' : sorted === 'desc' ? '↓' : '↕'}
                                                    </span>
                                                </button>
                                            ) : (
                                                flexRender(header.column.columnDef.header, header.getContext())
                                            )}
                                        </th>
                                    );
                                })}
                            </tr>
                        ))}
                    </thead>
                    <tbody className="divide-y divide-[#e3e3e0] dark:divide-[#3E3A3A]">
                        {rows.length === 0 ? (
                            <tr>
                                <td colSpan={columns.length} className="px-3.5 py-6 text-center text-[#706f6c]">
                                    {emptyText}
                                </td>
                            </tr>
                        ) : (
                            rows.map((row) => (
                                <tr key={row.id} className="bg-white dark:bg-[#161615]">
                                    {row.getAllCells().map((cell) => (
                                        <td key={cell.id} className="px-3.5 py-2.5 align-middle">
                                            {flexRender(cell.column.columnDef.cell, cell.getContext())}
                                        </td>
                                    ))}
                                </tr>
                            ))
                        )}
                    </tbody>
                </table>
            </div>

            {pageCount > 1 && (
                <div className="flex items-center justify-between text-xs text-[#706f6c] dark:text-[#A1A09A]">
                    <span>
                        Halaman {table.state.pagination.pageIndex + 1} dari {pageCount}
                    </span>
                    <div className="flex items-center gap-2">
                        <button
                            type="button"
                            onClick={() => table.previousPage()}
                            disabled={!table.getCanPreviousPage()}
                            className="cursor-pointer rounded-sm border border-[#e3e3e0] px-2.5 py-1 hover:border-black disabled:cursor-not-allowed disabled:opacity-40 dark:border-[#3E3A3A] dark:hover:border-white"
                        >
                            Sebelumnya
                        </button>
                        <button
                            type="button"
                            onClick={() => table.nextPage()}
                            disabled={!table.getCanNextPage()}
                            className="cursor-pointer rounded-sm border border-[#e3e3e0] px-2.5 py-1 hover:border-black disabled:cursor-not-allowed disabled:opacity-40 dark:border-[#3E3A3A] dark:hover:border-white"
                        >
                            Berikutnya
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}
