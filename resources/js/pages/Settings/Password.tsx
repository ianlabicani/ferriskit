import { Form, Head } from '@inertiajs/react';
import Heading from '@/components/heading';
import { FormField } from '@/components/form-field';
import { PasswordInput } from '@/components/password-input';
import { Button } from '@/components/ui/button';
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
                        <FormField name="current_password" label="Current password" error={errors.current_password}>
                            {(control) => <PasswordInput {...control} autoComplete="current-password" required />}
                        </FormField>
                        <FormField name="password" label="New password" error={errors.password}>
                            {(control) => <PasswordInput {...control} autoComplete="new-password" required />}
                        </FormField>
                        <FormField
                            name="password_confirmation"
                            label="Confirm password"
                            error={errors.password_confirmation}
                        >
                            {(control) => <PasswordInput {...control} autoComplete="new-password" required />}
                        </FormField>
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
