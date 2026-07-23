import React from 'react';

interface TableSkeletonProps {
  /** Number of skeleton rows */
  rows?: number;
  /** Number of columns */
  cols?: number;
  /** Show header row */
  showHeader?: boolean;
  className?: string;
}

/**
 * TableSkeleton — animated pulse placeholder for table/list content.
 * Supports dark mode and is accessible (aria-hidden).
 */
export function TableSkeleton({
  rows = 5,
  cols = 4,
  showHeader = true,
  className = '',
}: TableSkeletonProps) {
  const colWidths = ['w-1/4', 'w-1/3', 'w-1/5', 'w-1/4', 'w-1/6', 'w-2/5'];

  return (
    <div
      aria-hidden="true"
      className={`animate-pulse overflow-hidden rounded-xl border border-neutral-200 bg-white dark:border-neutral-700 dark:bg-neutral-800 ${className}`}
    >
      {showHeader && (
        <div className="flex items-center gap-4 border-b border-neutral-200 bg-neutral-50 px-4 py-3 dark:border-neutral-700 dark:bg-neutral-900/50">
          {Array.from({ length: cols }).map((_, i) => (
            <div
              key={i}
              className={`h-3 rounded bg-neutral-300 dark:bg-neutral-600 ${colWidths[i % colWidths.length]}`}
            />
          ))}
        </div>
      )}
      <div className="divide-y divide-neutral-100 dark:divide-neutral-700/50">
        {Array.from({ length: rows }).map((_, rowIdx) => (
          <div key={rowIdx} className="flex items-center gap-4 px-4 py-3.5">
            {Array.from({ length: cols }).map((_, colIdx) => (
              <div
                key={colIdx}
                className={`h-3 rounded bg-neutral-200 dark:bg-neutral-700 ${
                  colWidths[(rowIdx + colIdx) % colWidths.length]
                }`}
              />
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}

export default TableSkeleton;
