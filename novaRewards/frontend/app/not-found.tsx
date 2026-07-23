import Link from 'next/link';
import type { Metadata } from 'next';

export const metadata: Metadata = {
  title: '404 — Page Not Found | Nova Rewards',
  description: 'The page you are looking for does not exist.',
};

export default function NotFound() {
  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-6 bg-background p-8 text-center dark:bg-neutral-950">
      {/* Decorative blob */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 overflow-hidden"
      >
        <div className="absolute left-1/2 top-1/2 h-[40rem] w-[40rem] -translate-x-1/2 -translate-y-1/2 rounded-full bg-primary-600/10 blur-3xl dark:bg-primary-600/5" />
      </div>

      {/* Icon */}
      <div className="relative flex h-24 w-24 items-center justify-center rounded-full bg-primary-50 dark:bg-primary-900/30">
        <svg
          xmlns="http://www.w3.org/2000/svg"
          className="h-12 w-12 text-primary-600 dark:text-primary-400"
          fill="none"
          viewBox="0 0 24 24"
          stroke="currentColor"
          strokeWidth={1.5}
          aria-hidden="true"
        >
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            d="M9.172 16.172a4 4 0 015.656 0M9 10h.01M15 10h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z"
          />
        </svg>
      </div>

      {/* Heading */}
      <div className="relative space-y-2">
        <h1 className="text-8xl font-extrabold tracking-tight text-primary-600 dark:text-primary-400">
          404
        </h1>
        <h2 className="text-2xl font-semibold text-neutral-800 dark:text-neutral-100">
          Page not found
        </h2>
        <p className="max-w-md text-neutral-500 dark:text-neutral-400">
          The page you&apos;re looking for doesn&apos;t exist or has been moved. Check the URL or go
          back to the home page.
        </p>
      </div>

      {/* Actions */}
      <div className="relative flex flex-wrap items-center justify-center gap-3">
        <Link
          href="/"
          className="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-5 py-2.5 text-sm font-medium text-white transition-colors hover:bg-primary-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary-600 dark:bg-primary-500 dark:hover:bg-primary-400"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            className="h-4 w-4"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
            strokeWidth={2}
            aria-hidden="true"
          >
            <path strokeLinecap="round" strokeLinejoin="round" d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
          </svg>
          Go home
        </Link>
        <button
          onClick={() => window.history.back()}
          type="button"
          className="inline-flex items-center gap-2 rounded-lg border border-neutral-200 bg-white px-5 py-2.5 text-sm font-medium text-neutral-700 transition-colors hover:bg-neutral-50 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary-600 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-200 dark:hover:bg-neutral-800"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            className="h-4 w-4"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
            strokeWidth={2}
            aria-hidden="true"
          >
            <path strokeLinecap="round" strokeLinejoin="round" d="M15 19l-7-7 7-7" />
          </svg>
          Go back
        </button>
      </div>

      {/* Help links */}
      <p className="relative text-sm text-neutral-400 dark:text-neutral-500">
        Need help?{' '}
        <Link
          href="/dashboard"
          className="text-primary-600 underline-offset-4 hover:underline dark:text-primary-400"
        >
          Dashboard
        </Link>{' '}
        ·{' '}
        <Link
          href="mailto:support@nova-rewards.com"
          className="text-primary-600 underline-offset-4 hover:underline dark:text-primary-400"
        >
          Contact support
        </Link>
      </p>
    </div>
  );
}
