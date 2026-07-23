/**
 * ThemeContext — integrates with useThemeStore (Zustand) for dark mode persistence.
 * Re-exports useTheme from the store for backward compatibility.
 */
'use client';

import { useEffect } from 'react';
import { useThemeStore } from '../store/themeStore';

export { useThemeStore as useTheme };

export function ThemeProvider({ children }: { children: React.ReactNode }) {
  const syncWithSystem = useThemeStore((state) => state.syncWithSystem);

  useEffect(() => {
    // On mount, sync with system preference and set up listener
    syncWithSystem();
  }, [syncWithSystem]);

  return <>{children}</>;
}
