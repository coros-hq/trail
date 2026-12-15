import { useEffect, useState } from "react";
import {
  flexRender,
  getCoreRowModel,
  getPaginationRowModel,
  getSortedRowModel,
  useReactTable,
  type ColumnDef,
  type SortingState,
} from "@tanstack/react-table";
import { ArrowDown, ArrowUp, ChevronLeft, ChevronRight, ChevronsUpDown } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export const PAGE_SIZES = [5, 10, 25, 50];

export interface Paging {
  page: number;
  size: number;
  onChange: (page: number, size: number) => void;
}

interface Props<T> {
  columns: ColumnDef<T>[];
  data: T[];
  paging: Paging;
  noun: string;
  getRowId: (row: T) => string;
  initialSorting?: SortingState;
  /** Row to highlight; the table jumps to its page and scrolls it into view. */
  focusId?: string | null;
}

/** shadcn Table driven by TanStack Table. Page and page size live in the URL (via `paging`). */
export function DataTable<T>({ columns, data, paging, noun, getRowId, initialSorting = [], focusId }: Props<T>) {
  const [sorting, setSorting] = useState<SortingState>(initialSorting);

  const table = useReactTable({
    data,
    columns,
    getRowId,
    state: { sorting, pagination: { pageIndex: Math.max(0, paging.page - 1), pageSize: paging.size } },
    onSortingChange: setSorting,
    onPaginationChange: (updater) => {
      const cur = { pageIndex: Math.max(0, paging.page - 1), pageSize: paging.size };
      const next = typeof updater === "function" ? updater(cur) : updater;
      paging.onChange(next.pageIndex + 1, next.pageSize);
    },
    autoResetPageIndex: false,
    getCoreRowModel: getCoreRowModel(),
    getSortedRowModel: getSortedRowModel(),
    getPaginationRowModel: getPaginationRowModel(),
  });

  const total = data.length;
  const pageCount = Math.max(1, table.getPageCount());
  const pageIndex = Math.min(table.getState().pagination.pageIndex, pageCount - 1);
  const first = total === 0 ? 0 : pageIndex * paging.size + 1;
  const last = Math.min(total, (pageIndex + 1) * paging.size);

  // Asked to show a row (picked in the sidebar): go to its page, then scroll to it.
  useEffect(() => {
    if (!focusId) return;
    const i = table.getSortedRowModel().rows.findIndex((r) => r.id === focusId);
    if (i < 0) return;
    const page = Math.floor(i / paging.size) + 1;
    if (page !== paging.page) paging.onChange(page, paging.size);
    requestAnimationFrame(() => document.querySelector(`[data-row-id="${CSS.escape(focusId)}"]`)?.scrollIntoView({ block: "center" }));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focusId]);

  return (
    <div className="ledger overflow-hidden border bg-card">
      <Table>
        <TableHeader>
          {table.getHeaderGroups().map((hg) => (
            <TableRow key={hg.id} className="hover:bg-transparent">
              {hg.headers.map((h) => {
                const sorted = h.column.getIsSorted();
                return (
                  <TableHead key={h.id} aria-sort={sorted === "asc" ? "ascending" : sorted === "desc" ? "descending" : undefined} className="h-11">
                    {h.isPlaceholder ? null : h.column.getCanSort() ? (
                      <Button variant="ghost" size="sm" className="-ml-3 h-8 text-muted-foreground hover:text-foreground" onClick={h.column.getToggleSortingHandler()}>
                        {flexRender(h.column.columnDef.header, h.getContext())}
                        {sorted === "asc" ? <ArrowUp /> : sorted === "desc" ? <ArrowDown /> : <ChevronsUpDown className="opacity-50" />}
                      </Button>
                    ) : (
                      flexRender(h.column.columnDef.header, h.getContext())
                    )}
                  </TableHead>
                );
              })}
            </TableRow>
          ))}
        </TableHeader>
        <TableBody>
          {table.getRowModel().rows.length === 0 ? (
            <TableRow>
              <TableCell colSpan={columns.length} className="h-24 text-center text-muted-foreground">No {noun}.</TableCell>
            </TableRow>
          ) : (
            table.getRowModel().rows.map((row) => (
              <TableRow key={row.id} data-row-id={row.id} data-state={row.id === focusId ? "selected" : undefined} className="h-14">
                {row.getVisibleCells().map((cell) => (
                  <TableCell key={cell.id}>{flexRender(cell.column.columnDef.cell, cell.getContext())}</TableCell>
                ))}
              </TableRow>
            ))
          )}
        </TableBody>
      </Table>

      <nav aria-label={`${noun} pagination`} className="flex items-center justify-between gap-4 border-t px-4 py-2 text-sm text-muted-foreground">
        <p className="tabular-nums">{first} to {last} of {total} {noun}</p>
        <div className="flex items-center gap-2">
          <span id="rows-label" className="mr-1">Rows per page</span>
          <Select value={String(paging.size)} onValueChange={(v) => paging.onChange(1, Number(v))}>
            <SelectTrigger size="sm" className="w-[4.5rem]" aria-labelledby="rows-label"><SelectValue /></SelectTrigger>
            <SelectContent>
              {PAGE_SIZES.map((n) => <SelectItem key={n} value={String(n)}>{n}</SelectItem>)}
            </SelectContent>
          </Select>
          <span className="min-w-24 text-center tabular-nums text-foreground/80">Page {pageIndex + 1} of {pageCount}</span>
          <Button variant="outline" size="icon" className="size-8" aria-label="Previous page" disabled={pageIndex <= 0} onClick={() => table.previousPage()}><ChevronLeft /></Button>
          <Button variant="outline" size="icon" className="size-8" aria-label="Next page" disabled={pageIndex >= pageCount - 1} onClick={() => table.nextPage()}><ChevronRight /></Button>
        </div>
      </nav>
    </div>
  );
}
