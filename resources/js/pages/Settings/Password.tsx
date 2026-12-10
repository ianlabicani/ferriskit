import { Form, Head } from '@inertiajs/react';
import Heading from '@/components/heading';
import { InputError } from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { edit, update } from '@/routes/settings/password';

export default function Password() {
    return (
        <div className="flex flex-col gap-6">
            <Head title="Password" />
            <Heading
                variant="small"
                title="Update password"
                description="Use a long, random password to stay secure."
            />
            <Form
                action={update()}
                options={{ preserveScroll: true }}
                resetOnError
                resetOnSuccess
                className="flex max-w-md flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="grid gap-2">
                            <Label htmlFor="current_password">Current password</Label>
                            <Input
                                id="current_password"
                                name="current_password"
                                type="password"
                                autoComplete="current-password"
                                required
                            />
                            <InputError message={errors.current_password} />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="password">New password</Label>
                            <Input id="password" name="password" type="password" autoComplete="new-password" required />
                            <InputError message={errors.password} />
                        </div>
                        <div className="grid gap-2">
                            <Label htmlFor="password_confirmation">Confirm password</Label>
                            <Input
                                id="password_confirmation"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                required
                            />
                        </div>
                        <Button type="submit" className="self-start" disabled={processing}>
                            Update password
                        </Button>
                    </>
                )}
            </Form>
        </div>
    );
}

Password.layout = {
    breadcrumbs: [{ title: 'Password', href: edit() }],
};
