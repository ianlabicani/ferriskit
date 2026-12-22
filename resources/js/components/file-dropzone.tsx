import { router } from '@inertiajs/react';
import { File as FileIcon, Upload, X } from 'lucide-react';
import type { ClipboardEvent, DragEvent } from 'react';
import { useEffect, useEffectEvent, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { acceptsFile, describeAccept, formatBytes } from '@/lib/files';
import { cn } from '@/lib/utils';

type Props = {
    id: string;
    name: string;
    'aria-invalid'?: boolean;
    'aria-describedby'?: string;
    /** The types to take, as in the `accept` attribute: "image/png,.pdf". */
    accept?: string;
    /** The largest size of one file. */
    maxBytes?: number;
    /** Takes several files, submitted as an array. */
    multiple?: boolean;
    disabled?: boolean;
    /** The form's upload progress, from `<Form>` or `useForm`. */
    progress?: { percentage?: number } | null;
    /** The files after each change, for a `useForm` form; `<Form>` reads them from the input. */
    onFilesChange?: (files: File[]) => void;
    className?: string;
};

function isSameFile(a: File, b: File): boolean {
    return a.name === b.name && a.size === b.size && a.lastModified === b.lastModified;
}

function carriesFiles(event: { dataTransfer: DataTransfer | null }): boolean {
    return event.dataTransfer?.types.includes('Files') ?? false;
}

/** Put files in the input as if the user had picked them. */
function chooseFiles(input: HTMLInputElement, files: Iterable<File>): void {
    const transfer = new DataTransfer();

    for (const file of files) {
        transfer.items.add(file);
    }

    input.files = transfer.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
}

/** A file that misses the drop zone would otherwise open in the tab, in place of the page. */
function useIgnoreMissedDrops(): void {
    useEffect(() => {
        const ignore = (event: globalThis.DragEvent) => {
            if (!event.defaultPrevented && carriesFiles(event)) {
                event.preventDefault();

                if (event.dataTransfer) {
                    event.dataTransfer.dropEffect = 'none';
                }
            }
        };

        window.addEventListener('dragover', ignore);
        window.addEventListener('drop', ignore);

        return () => {
            window.removeEventListener('dragover', ignore);
            window.removeEventListener('drop', ignore);
        };
    }, []);
}

function Thumbnail({ file }: { file: File }) {
    const image = useRef<HTMLImageElement>(null);

    useEffect(() => {
        const url = URL.createObjectURL(file);

        if (image.current) {
            image.current.src = url;
        }

        return () => URL.revokeObjectURL(url);
    }, [file]);

    return <img ref={image} alt="" className="size-10 shrink-0 rounded-md object-cover" />;
}

/**
 * Takes files by drag and drop, paste, or the browser's picker, inside a `FormField`. A native file
 * input covers the zone and holds the files, so it submits with the form and works by keyboard,
 * touch, and screen reader. A file of the wrong type or size is refused here only to save the user
 * an upload; the server validates it again.
 */
export function FileDropzone({
    id,
    name,
    accept,
    maxBytes,
    multiple = false,
    disabled = false,
    progress,
    onFilesChange,
    className,
    'aria-invalid': invalid,
    'aria-describedby': describedBy,
}: Props) {
    const input = useRef<HTMLInputElement>(null);
    const chosen = useRef<File[]>([]);
    const [files, setFiles] = useState<File[]>([]);
    const [problems, setProblems] = useState<string[]>([]);
    const [isOver, setIsOver] = useState(false);
    const fieldName = multiple && !name.endsWith('[]') ? `${name}[]` : name;
    const problemsId = `${id}-problems`;

    useIgnoreMissedDrops();

    const refusal = (file: File): string | null => {
        if (!acceptsFile(file, accept)) {
            return `${file.name} was not added. Choose a ${describeAccept(accept ?? '')} file.`;
        }

        if (maxBytes !== undefined && file.size > maxBytes) {
            return `${file.name} was not added. It is ${formatBytes(file.size)}, and the limit is ${formatBytes(maxBytes)}.`;
        }

        return null;
    };

    const keep = (element: HTMLInputElement, next: File[]): void => {
        const transfer = new DataTransfer();
        next.forEach((file) => transfer.items.add(file));
        element.files = transfer.files;

        // An empty file input submits a nameless empty file, which also makes an untouched form
        // look changed, so the input has a name only while it holds a file. It is set here as well
        // as in the markup, because the form reads its fields before React renders.
        if (next.length === 0) {
            element.removeAttribute('name');
        } else {
            element.name = fieldName;
        }

        chosen.current = next;
        setFiles(next);
        onFilesChange?.(next);
    };

    const takeChosenFiles = useEffectEvent((element: HTMLInputElement) => {
        const incoming = Array.from(element.files ?? []);
        const refused = incoming.map(refusal);
        const accepted = incoming.filter((_, index) => refused[index] === null);
        const messages = refused.filter((message) => message !== null);

        if (multiple) {
            const added = accepted.filter((file) => !chosen.current.some((kept) => isSameFile(kept, file)));
            keep(element, [...chosen.current, ...added]);
        } else {
            keep(element, accepted.length ? accepted.slice(0, 1) : chosen.current);

            if (accepted.length > 1) {
                messages.push(`Only one file can be added, so ${accepted[0]?.name} was kept.`);
            }
        }

        setProblems(messages);
    });

    const forgetFiles = useEffectEvent((element: HTMLInputElement) => {
        if (chosen.current.length > 0) {
            keep(element, []);
        }

        setProblems([]);
    });

    useEffect(() => {
        const element = input.current;

        if (!element) {
            return;
        }

        const form = element.form;
        // A listener on the input itself runs before the form's, so <Form> compares the final files.
        const change = () => takeChosenFiles(element);
        const reset = () => forgetFiles(element);

        element.addEventListener('change', change);
        form?.addEventListener('reset', reset);

        // Resetting only some fields, as `resetOnError={['photo']}` does, fires no reset event.
        const stopListening = router.on('finish', () => {
            if (element.files?.length === 0) {
                reset();
            }
        });

        return () => {
            element.removeEventListener('change', change);
            form?.removeEventListener('reset', reset);
            stopListening();
        };
    }, []);

    function addFrom(event: DragEvent | ClipboardEvent, list: FileList): void {
        if (list.length === 0) {
            return;
        }

        event.preventDefault();

        if (input.current && !disabled) {
            chooseFiles(input.current, Array.from(list));
        }
    }

    function remove(file: File): void {
        if (!input.current) {
            return;
        }

        chosen.current = chosen.current.filter((kept) => kept !== file);
        chooseFiles(input.current, chosen.current);
        input.current.focus();
    }

    return (
        <div
            className={cn('grid min-w-0 gap-2', className)}
            onPaste={(event) => addFrom(event, event.clipboardData.files)}
        >
            <div
                data-slot="file-dropzone"
                data-over={isOver || undefined}
                onDragOver={(event) => {
                    if (carriesFiles(event) && !disabled) {
                        event.preventDefault();
                        event.dataTransfer.dropEffect = 'copy';
                        setIsOver(true);
                    }
                }}
                onDragLeave={(event) => {
                    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
                        setIsOver(false);
                    }
                }}
                onDrop={(event) => {
                    setIsOver(false);
                    addFrom(event, event.dataTransfer.files);
                }}
                className={cn(
                    'border-muted-foreground/50 text-muted-foreground hover:bg-muted/50 relative flex min-h-28 flex-col items-center justify-center gap-2 rounded-md border border-dashed p-4 text-center text-sm transition-colors',
                    'has-[:focus-visible]:border-ring has-[:focus-visible]:ring-ring/50 has-[:focus-visible]:ring-[3px]',
                    isOver && 'border-ring bg-muted text-foreground',
                    invalid && 'border-destructive',
                    disabled && 'opacity-50',
                )}
            >
                <Upload aria-hidden="true" className="size-5" />
                <span aria-hidden="true">
                    {isOver
                        ? 'Drop to add'
                        : `Drag ${multiple ? 'files' : 'a file'} here or choose ${multiple ? 'them' : 'one'}`}
                </span>
                <Input
                    ref={input}
                    id={id}
                    name={files.length > 0 ? fieldName : undefined}
                    type="file"
                    accept={accept}
                    multiple={multiple}
                    disabled={disabled}
                    aria-invalid={invalid}
                    aria-describedby={
                        [describedBy, problems.length > 0 && problemsId].filter(Boolean).join(' ') || undefined
                    }
                    className="absolute inset-0 h-full cursor-pointer opacity-0 disabled:opacity-0"
                />
            </div>

            <div id={problemsId} role="status" className="empty:-mt-2">
                {problems.map((problem) => (
                    <p key={problem} className="text-destructive text-sm wrap-anywhere">
                        {problem}
                    </p>
                ))}
            </div>

            {files.length > 0 && (
                <ul aria-label="Chosen files" className="grid min-w-0 gap-2">
                    {files.map((file) => (
                        <li
                            key={`${file.name}-${file.size}-${file.lastModified}`}
                            className="flex min-w-0 items-center gap-3 text-sm"
                        >
                            {file.type.startsWith('image/') ? (
                                <Thumbnail file={file} />
                            ) : (
                                <FileIcon aria-hidden="true" className="text-muted-foreground m-2.5 size-5 shrink-0" />
                            )}
                            <span className="min-w-0 flex-1 truncate">{file.name}</span>
                            <span className="text-muted-foreground shrink-0 tabular-nums">
                                {formatBytes(file.size)}
                            </span>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon"
                                disabled={disabled}
                                aria-label={`Remove ${file.name}`}
                                onClick={() => remove(file)}
                            >
                                <X aria-hidden="true" />
                            </Button>
                        </li>
                    ))}
                </ul>
            )}

            {progress && (
                <p className="text-muted-foreground text-sm tabular-nums">
                    Uploading… {Math.round(progress.percentage ?? 0)}%
                </p>
            )}
        </div>
    );
}
