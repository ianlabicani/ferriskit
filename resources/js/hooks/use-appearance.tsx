import type { MouseEvent as ReactMouseEvent } from 'react';
import { useSyncExternalStore } from 'react';
import { flushSync } from 'react-dom';

export type ResolvedAppearance = 'light' | 'dark';
export type Appearance = ResolvedAppearance | 'system';

export type UseAppearanceReturn = {
    readonly appearance: Appearance;
    readonly resolvedAppearance: ResolvedAppearance;
    readonly updateAppearance: (mode: Appearance, event?: ReactMouseEvent<HTMLElement>) => void;
};

const listeners = new Set<() => void>();
let currentAppearance: Appearance = 'system';

/** How long the theme ripple reveal takes, and how wide its soft edge is. */
const REVEAL_DURATION = 750;
const REVEAL_FEATHER = 96;

let featherSupported: boolean | null = null;

const prefersDark = (): boolean => {
    if (typeof window === 'undefined') {
        return false;
    }

    return window.matchMedia('(prefers-color-scheme: dark)').matches;
};

const setCookie = (name: string, value: string, days = 365): void => {
    if (typeof document === 'undefined') {
        return;
    }

    const maxAge = days * 24 * 60 * 60;
    document.cookie = `${name}=${value};path=/;max-age=${maxAge};SameSite=Lax`;
};

const getStoredAppearance = (): Appearance => {
    if (typeof window === 'undefined') {
        return 'system';
    }

    return (localStorage.getItem('appearance') as Appearance) || 'system';
};

const isDarkMode = (appearance: Appearance): boolean => {
    return appearance === 'dark' || (appearance === 'system' && prefersDark());
};

const applyTheme = (appearance: Appearance): void => {
    if (typeof document === 'undefined') {
        return;
    }

    const isDark = isDarkMode(appearance);

    document.documentElement.classList.toggle('dark', isDark);
    document.documentElement.style.colorScheme = isDark ? 'dark' : 'light';
};

const subscribe = (callback: () => void) => {
    listeners.add(callback);

    return () => listeners.delete(callback);
};

const notify = (): void => listeners.forEach((listener) => listener());

const mediaQuery = (): MediaQueryList | null => {
    if (typeof window === 'undefined') {
        return null;
    }

    return window.matchMedia('(prefers-color-scheme: dark)');
};

const handleSystemThemeChange = (): void => {
    applyTheme(currentAppearance);
    notify();
};

/** Where the new theme's circle grows from: the click, or the button's centre from the keyboard. */
function transitionOrigin(event?: ReactMouseEvent<HTMLElement>): { x: number; y: number } | null {
    if (!event) {
        return null;
    }

    const fromKeyboard = event.detail === 0 && event.clientX === 0 && event.clientY === 0;

    if (!fromKeyboard) {
        return { x: event.clientX, y: event.clientY };
    }

    const bounds = event.currentTarget.getBoundingClientRect();

    return {
        x: bounds.left + bounds.width / 2,
        y: bounds.top + bounds.height / 2,
    };
}

/**
 * A soft-edged reveal animates a registered `--theme-reveal` length inside a radial mask. Where
 * registering it is not possible, the reveal falls back to a hard-edged circle.
 */
function canFeatherReveal(): boolean {
    if (featherSupported !== null) {
        return featherSupported;
    }

    try {
        CSS.registerProperty({
            name: '--theme-reveal',
            syntax: '<length>',
            inherits: true,
            initialValue: '0px',
        });
        featherSupported = true;
    } catch (error) {
        featherSupported = error instanceof DOMException && error.name === 'InvalidModificationError';
    }

    return featherSupported;
}

export function initializeTheme(): void {
    if (typeof window === 'undefined') {
        return;
    }

    if (!localStorage.getItem('appearance')) {
        localStorage.setItem('appearance', 'system');
        setCookie('appearance', 'system');
    }

    currentAppearance = getStoredAppearance();
    applyTheme(currentAppearance);

    // Set up system theme change listener
    mediaQuery()?.addEventListener('change', handleSystemThemeChange);
}

export function useAppearance(): UseAppearanceReturn {
    const appearance: Appearance = useSyncExternalStore(
        subscribe,
        () => currentAppearance,
        () => 'system',
    );

    // Its own store, because the system can change while the appearance stays "system".
    const resolvedAppearance: ResolvedAppearance = useSyncExternalStore(
        subscribe,
        () => (isDarkMode(currentAppearance) ? 'dark' : 'light'),
        () => 'light',
    );

    const updateAppearance = (mode: Appearance, event?: ReactMouseEvent<HTMLElement>): void => {
        const previousDark = isDarkMode(currentAppearance);
        const nextDark = isDarkMode(mode);

        const applyNow = (): void => {
            currentAppearance = mode;

            // Store in localStorage for client-side persistence...
            localStorage.setItem('appearance', mode);

            // Store in cookie for SSR...
            setCookie('appearance', mode);

            applyTheme(mode);
            flushSync(() => notify());
        };

        const origin = transitionOrigin(event);
        if (
            previousDark === nextDark ||
            origin === null ||
            typeof document === 'undefined' ||
            !('startViewTransition' in document) ||
            window.matchMedia('(prefers-reduced-motion: reduce)').matches
        ) {
            applyNow();

            return;
        }

        const x = Math.min(Math.max(origin.x, 0), window.innerWidth);
        const y = Math.min(Math.max(origin.y, 0), window.innerHeight);
        const radius = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y));
        const soft = canFeatherReveal();
        const root = document.documentElement;
        root.style.setProperty('--theme-x', `${x}px`);
        root.style.setProperty('--theme-y', `${y}px`);
        root.classList.toggle('theme-reveal-soft', soft);

        const transition = document.startViewTransition(applyNow);

        void transition.ready.then(() => {
            root.animate(
                soft
                    ? {
                          '--theme-reveal': ['0px', `${radius + REVEAL_FEATHER}px`],
                      }
                    : {
                          clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${radius}px at ${x}px ${y}px)`],
                      },
                {
                    duration: REVEAL_DURATION,
                    easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
                    fill: 'forwards',
                    pseudoElement: '::view-transition-new(root)',
                },
            );
        });
        void transition.finished.finally(() => root.classList.remove('theme-reveal-soft'));
    };

    return { appearance, resolvedAppearance, updateAppearance } as const;
}
