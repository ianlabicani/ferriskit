import { Monitor, Moon, Sun } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { SidebarMenu, SidebarMenuButton, SidebarMenuItem, useSidebar } from '@/components/ui/sidebar';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useAppearance } from '@/hooks/use-appearance';
import type { Appearance } from '@/hooks/use-appearance';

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
        <ToggleGroup
            type="single"
            variant="outline"
            value={appearance}
            onValueChange={(value) => value && updateAppearance(value as Appearance)}
            className="w-full"
            aria-label="Theme"
        >
            {choices.map(({ value, label, icon: Icon }) => (
                <ToggleGroupItem key={value} value={value} aria-label={label} title={label} className="flex-1">
                    <Icon />
                </ToggleGroupItem>
            ))}
        </ToggleGroup>
    );
}
