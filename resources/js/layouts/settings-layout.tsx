import { Link, usePage } from '@inertiajs/react';
import {
    Bot,
    Fingerprint,
    KeyRound,
    KeySquare,
    LockKeyhole,
    ShieldCheck,
    Smartphone,
    UserRound,
    Users,
} from 'lucide-react';
import type { PropsWithChildren } from 'react';
import Heading from '@/components/heading';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { useCurrentUrl } from '@/hooks/use-current-url';
import { cn, toUrl } from '@/lib/utils';
import { edit as aiAssistants } from '@/routes/settings/ai_assistants';
import { index as apiTokens } from '@/routes/settings/api_tokens';
import { edit as passkeys } from '@/routes/settings/passkeys';
import { edit as password } from '@/routes/settings/password';
import { index as permissions } from '@/routes/settings/permissions';
import { edit as profile } from '@/routes/settings/profile';
import { index as roles } from '@/routes/settings/roles';
import { edit as twoFactor } from '@/routes/settings/two_factor';
import { index as users } from '@/routes/settings/users';
import type { NavItem } from '@/types/navigation';

const accountItems: NavItem[] = [
    { title: 'Profile', href: profile(), icon: UserRound },
    { title: 'Password', href: password(), icon: LockKeyhole },
    { title: 'Two-factor', href: twoFactor(), icon: Smartphone },
    { title: 'Passkeys', href: passkeys(), icon: Fingerprint },
    { title: 'AI assistants', href: aiAssistants(), icon: Bot },
    { title: 'API tokens', href: apiTokens(), icon: KeySquare },
];

/** The access-control pages, each shown only to who may open it, as its policy decides. */
function accessControlItems(can: { viewRoles: boolean; viewPermissions: boolean; viewUsers: boolean }): NavItem[] {
    return [
        ...(can.viewUsers ? [{ title: 'Users', href: users(), icon: Users }] : []),
        ...(can.viewRoles ? [{ title: 'Roles', href: roles(), icon: ShieldCheck }] : []),
        ...(can.viewPermissions ? [{ title: 'Permissions', href: permissions(), icon: KeyRound }] : []),
    ];
}

function SettingsNavLink({ item }: { item: NavItem }) {
    const { isCurrentOrParentUrl } = useCurrentUrl();

    return (
        <Button
            size="sm"
            variant="ghost"
            asChild
            className={cn('w-full justify-start', { 'bg-muted': isCurrentOrParentUrl(item.href) })}
        >
            <Link href={item.href}>
                {item.icon && <item.icon className="size-4" />}
                {item.title}
            </Link>
        </Button>
    );
}

/** Settings: the user's own account, then the access-control pages they may open. */
export default function SettingsLayout({ children }: PropsWithChildren) {
    const page = usePage();
    const adminItems = accessControlItems(page.props.auth.can);
    const isAccountPage = accountItems.some((item) => toUrl(item.href) === new URL(page.url, 'http://x').pathname);

    return (
        <div className="px-4 py-6">
            <Heading
                title="Settings"
                description={
                    adminItems.length > 0
                        ? 'Manage your account, and who can do what in the app'
                        : 'Manage your profile and account settings'
                }
            />
            <div className="flex flex-col lg:flex-row lg:space-x-12">
                <aside className="w-full max-w-xl lg:w-48">
                    <nav className="flex flex-col space-y-1" aria-label="Settings">
                        {accountItems.map((item) => (
                            <SettingsNavLink key={item.title} item={item} />
                        ))}
                        {adminItems.length > 0 && <Separator className="my-2" />}
                        {adminItems.map((item) => (
                            <SettingsNavLink key={item.title} item={item} />
                        ))}
                    </nav>
                </aside>
                <Separator className="my-6 lg:hidden" />
                <div className={cn('min-w-0 flex-1', isAccountPage && 'md:max-w-2xl')}>
                    <section className={cn('space-y-12', isAccountPage && 'max-w-xl')}>{children}</section>
                </div>
            </div>
        </div>
    );
}
