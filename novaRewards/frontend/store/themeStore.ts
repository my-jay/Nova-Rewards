import { create } from 'zustand';
import { persist, devtools } from 'zustand/middleware';

type Theme = 'light' | 'dark' | 'system';

interface ThemeState {
  /** The user's explicitly chosen theme preference */
  theme: Theme;
  /** Resolved theme after applying system preference */
  resolvedTheme: 'light' | 'dark';

  /** Set a new theme and apply it to the document root */
  setTheme: (theme: Theme) => void;
  /** Toggle between light and dark (ignores system) */
  toggleTheme: () => void;
  /** Called on mount to sync with system preference */
  syncWithSystem: () => void;
}

function getSystemTheme(): 'light' | 'dark' {
  if (typeof window === 'undefined') return 'light';
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

function applyThemeToDOM(resolvedTheme: 'light' | 'dark') {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  if (resolvedTheme === 'dark') {
    root.classList.add('dark');
    root.setAttribute('data-theme', 'dark');
  } else {
    root.classList.remove('dark');
    root.setAttribute('data-theme', 'light');
  }
}

function resolve(theme: Theme): 'light' | 'dark' {
  return theme === 'system' ? getSystemTheme() : theme;
}

export const useThemeStore = create<ThemeState>()(
  devtools(
    persist(
      (set, get) => ({
        theme: 'system',
        resolvedTheme: 'light',

        setTheme: (theme) => {
          const resolvedTheme = resolve(theme);
          applyThemeToDOM(resolvedTheme);
          set({ theme, resolvedTheme }, false, 'theme/setTheme');
        },

        toggleTheme: () => {
          const current = get().resolvedTheme;
          const next = current === 'dark' ? 'light' : 'dark';
          applyThemeToDOM(next);
          set({ theme: next, resolvedTheme: next }, false, 'theme/toggleTheme');
        },

        syncWithSystem: () => {
          const { theme } = get();
          const resolvedTheme = resolve(theme);
          applyThemeToDOM(resolvedTheme);
          set({ resolvedTheme }, false, 'theme/syncWithSystem');

          // Watch for OS-level theme changes when user chose "system"
          if (typeof window !== 'undefined') {
            const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
            const handler = () => {
              if (get().theme === 'system') {
                const next = getSystemTheme();
                applyThemeToDOM(next);
                set({ resolvedTheme: next }, false, 'theme/systemChange');
              }
            };
            // Remove old listener to avoid duplicates, then add fresh one
            mediaQuery.removeEventListener('change', handler);
            mediaQuery.addEventListener('change', handler);
          }
        },
      }),
      {
        name: 'nova-theme-storage',
        partialize: (state) => ({ theme: state.theme }),
        onRehydrateStorage: () => (state) => {
          // After hydration, apply the persisted theme immediately
          if (state) {
            const resolvedTheme = resolve(state.theme);
            applyThemeToDOM(resolvedTheme);
            state.resolvedTheme = resolvedTheme;
          }
        },
      }
    ),
    { name: 'ThemeStore' }
  )
);
