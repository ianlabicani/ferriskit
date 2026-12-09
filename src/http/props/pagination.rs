use laravel::pagination::Paginator;
use serde::Serialize;
use ts_rs::TS;

/// How many page links show on each side of the current one.
const ON_EACH_SIDE: u64 = 2;

/// The pagination controls under a list: an index page sends its rows separately, and this beside
/// them. See `.ai/rules/props.md`.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PaginationProps {
    pub current_page: u64,
    pub last_page: u64,
    pub total: u64,
    pub previous_url: Option<String>,
    pub next_url: Option<String>,
    pub pages: Vec<PageLink>,
}

#[derive(Serialize, TS)]
pub struct PageLink {
    pub page: u64,
    pub url: String,
    pub active: bool,
}

impl<T> From<&Paginator<T>> for PaginationProps {
    fn from(paginator: &Paginator<T>) -> Self {
        let current = paginator.current_page();
        let last = paginator.last_page();
        let first_shown = current.saturating_sub(ON_EACH_SIDE).max(1);
        let last_shown = (current + ON_EACH_SIDE).min(last);

        Self {
            current_page: current,
            last_page: last,
            total: paginator.total(),
            previous_url: paginator.previous_page_url(),
            next_url: paginator.next_page_url(),
            pages: (first_shown..=last_shown)
                .map(|page| PageLink {
                    page,
                    url: paginator.url(page),
                    active: page == current,
                })
                .collect(),
        }
    }
}

/// A list page's search box, sent back so the page shows what it filtered by.
#[derive(Serialize, TS)]
pub struct SearchFilters {
    pub search: Option<String>,
}
