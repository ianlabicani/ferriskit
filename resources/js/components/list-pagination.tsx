import {
    Pagination,
    PaginationContent,
    PaginationItem,
    PaginationLink,
    PaginationNext,
    PaginationPrevious,
} from '@/components/ui/pagination';
import type { PaginationProps } from '@/types/generated';

/** The page links under a list, from the `pagination` prop every index page sends. */
export function ListPagination({ pagination }: { pagination: PaginationProps }) {
    if (pagination.lastPage <= 1) {
        return null;
    }

    return (
        <Pagination>
            <PaginationContent>
                {pagination.previousUrl && (
                    <PaginationItem>
                        <PaginationPrevious href={pagination.previousUrl} />
                    </PaginationItem>
                )}
                {pagination.pages.map((link) => (
                    <PaginationItem key={link.page}>
                        <PaginationLink href={link.url} isActive={link.active}>
                            {link.page}
                        </PaginationLink>
                    </PaginationItem>
                ))}
                {pagination.nextUrl && (
                    <PaginationItem>
                        <PaginationNext href={pagination.nextUrl} />
                    </PaginationItem>
                )}
            </PaginationContent>
        </Pagination>
    );
}
