import React from 'react';

interface CardSkeletonProps {
  /** Number of skeleton cards to render */
  count?: number;
  /** Extra Tailwind classes on each card */
  className?: string;
}

/**
 * CardSkeleton — animated pulse placeholder for card-shaped content.
 * Supports dark mode and is accessible (aria-hidden).
 */
export function CardSkeleton({ count = 1, className = '' }: CardSkeletonProps) {
  return (
    <>
      {Array.from({ length: count }).map((_, i) => (
        <div
          key={i}
          aria-hidden="true"
          className={`animate-pulse rounded-xl border border-neutral-200 bg-white p-5 shadow-sm dark:border-neutral-700 dark:bg-neutral-800 ${className}`}
        >
          {/* Avatar / icon placeholder */}
          <div className="mb-4 flex items-center gap-3">
            <div className="h-10 w-10 rounded-full bg-neutral-200 dark:bg-neutral-700" />
            <div className="flex-1 space-y-2">
              <div className="h-3 w-1/2 rounded bg-neutral-200 dark:bg-neutral-700" />
              <div className="h-2.5 w-1/3 rounded bg-neutral-200 dark:bg-neutral-700" />
            </div>
          </div>
          {/* Body lines */}
          <div className="space-y-2">
            <div className="h-3 rounded bg-neutral-200 dark:bg-neutral-700" />
            <div className="h-3 w-5/6 rounded bg-neutral-200 dark:bg-neutral-700" />
            <div className="h-3 w-4/6 rounded bg-neutral-200 dark:bg-neutral-700" />
          </div>
          {/* Footer / metric */}
          <div className="mt-5 flex items-center justify-between">
            <div className="h-6 w-20 rounded bg-neutral-200 dark:bg-neutral-700" />
            <div className="h-8 w-24 rounded-lg bg-neutral-200 dark:bg-neutral-700" />
          </div>
        </div>
      ))}
    </>
  );
}

export default CardSkeleton;
