import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { initials } from '@/lib/initials';
import type { AuthUser } from '@/types/generated';

export function UserInfo({ user, showEmail = false }: { user: AuthUser; showEmail?: boolean }) {
    return (
        <>
            <Avatar className="size-8 overflow-hidden rounded-full">
                <AvatarFallback className="rounded-lg bg-muted text-foreground">{initials(user.name)}</AvatarFallback>
            </Avatar>
            <div className="grid flex-1 text-left text-sm leading-tight">
                <span className="truncate font-medium">{user.name}</span>
                {showEmail && <span className="truncate text-xs text-muted-foreground">{user.email}</span>}
            </div>
        </>
    );
}
