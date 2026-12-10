import { Monitor, Moon, Sun } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem, useSidebar } from '@/components/ui/sidebar';
import { useAppearance } from '@/hooks/use-appearance';
import type { Appearance } from '@/hooks/use-appearance';
import { cn } from '@/lib/utils';

const choices: { value: Appearance; label: string; icon: LucideIcon }[] = [
    { value: 'light', label: 'Light', icon: Sun },
    { value: 'dark', label: 'Dark', icon: Moon },
    { value: 'system', label: 'System', icon: Monitor },
];

/** Light, dark, or the system's theme, remembered in the browser. Collapsed, one button cycles them. */
export function AppearanceToggle() {
    const { appearance, updateAppearance } = useAppearance();
    const { state, isMobile } = useSidebar();
    const current = choices.findIndex((choice) => choice.value === appearance);

    if (state === 'collapsed' && !isMobile) {
        const { label, icon: Icon } = choices[current];
        const next = choices[(current + 1) % choices.length];

        return (
            <SidebarMenu>
                <SidebarMenuItem>
                    <SidebarMenuButton
                        tooltip={{ children: `Theme: ${label}` }}
                        onClick={() => updateAppearance(next.value)}
                    >
                        <Icon />
                        <span>Theme: {label}</span>
                    </SidebarMenuButton>
                </SidebarMenuItem>
            </SidebarMenu>
        );
    }

    return (
        <div className="flex gap-0.5 rounded-lg bg-neutral-100 p-1 dark:bg-neutral-800" role="group" aria-label="Theme">
            {choices.map(({ value, label, icon: Icon }) => (
                <Button
                    key={value}
                    type="button"
                    variant="ghost"
                    size="sm"
                    aria-pressed={appearance === value}
                    onClick={() => updateAppearance(value)}
                    className={cn(
                        'h-auto min-w-0 flex-1 gap-0 rounded-md px-1 py-1.5 font-normal transition-colors',
                        appearance === value
                            ? 'bg-white shadow-xs dark:bg-neutral-700 dark:text-neutral-100'
                            : 'text-neutral-500 hover:bg-neutral-200/60 hover:text-black dark:text-neutral-400 dark:hover:bg-neutral-700/60',
                    )}
                >
                    <Icon className="size-4" />
                    <span className="ml-1 text-sm">{label}</span>
                </Button>
            ))}
        </div>
    );
}
