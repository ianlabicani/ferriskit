use std::future::Future;

use laravel::http::StatusCode;
use laravel::str::Uuid;
use serde::Serialize;
use serde_json::{Value, json};

use super::Member;
use super::tool::Running;

const JSON: &str = "application/json";

/// Records an AI client can read by address, `app://{COLLECTION}/{id}`, without calling a tool.
/// Reading one never changes anything. The server runs `authorize` before `list` and `read`.
pub trait Resource: Send + Sync + 'static {
    type Caller: Sync;
    type Output: Serialize;

    /// The first part of the address, such as `roles`.
    const COLLECTION: &'static str;
    const TITLE: &'static str;
    const DESCRIPTION: &'static str;

    fn authorize(caller: &Self::Caller) -> impl Future<Output = laravel::Result<()>> + Send;

    fn list(caller: &Self::Caller, page: u64) -> impl Future<Output = laravel::Result<Listed>> + Send;

    fn read(caller: &Self::Caller, id: Uuid) -> impl Future<Output = laravel::Result<Self::Output>> + Send;
}

/// One page of a collection: each record's id and name.
pub struct Listed {
    pub records: Vec<(Uuid, String)>,
    pub last_page: u64,
}

/// A collection in a server's list.
pub struct Readable<C: 'static> {
    pub(super) collection: &'static str,
    pub(super) template: fn() -> Value,
    list: for<'a> fn(&'a C, u64) -> Running<'a, Option<Listed>>,
    read: for<'a> fn(&'a C, Uuid) -> Running<'a, Value>,
}

impl Readable<Member> {
    pub const fn signed_in<R: Resource<Caller = Member>>() -> Self {
        Self {
            collection: R::COLLECTION,
            template: || {
                json!({
                    "uriTemplate": format!("app://{}/{{id}}", R::COLLECTION),
                    "name": R::COLLECTION,
                    "title": R::TITLE,
                    "description": R::DESCRIPTION,
                    "mimeType": JSON,
                })
            },
            list: |caller, page| {
                Box::pin(async move {
                    if !allowed(R::authorize(caller).await)? {
                        return Ok(None);
                    }
                    R::list(caller, page).await.map(Some)
                })
            },
            read: |caller, id| {
                Box::pin(async move {
                    R::authorize(caller).await?;
                    Ok(serde_json::to_value(R::read(caller, id).await?)?)
                })
            },
        }
    }
}

/// Whether the caller may, where a refusal only shortens a list.
pub(super) fn allowed(authorized: laravel::Result<()>) -> laravel::Result<bool> {
    match authorized {
        Ok(()) => Ok(true),
        Err(error) if error.status() == StatusCode::FORBIDDEN => Ok(false),
        Err(error) => Err(error),
    }
}

/// One page of what the caller may read, collection after collection. The cursor is
/// `{collection}:{page}`; `None` when it is not one of ours.
pub(super) async fn list<C>(
    readables: &[Readable<C>],
    caller: &C,
    cursor: Option<&str>,
) -> laravel::Result<Option<Value>> {
    let (mut index, mut page) = match cursor.map(|cursor| place(readables, cursor)) {
        None => (0, 1),
        Some(Some(place)) => place,
        Some(None) => return Ok(None),
    };
    while let Some(readable) = readables.get(index) {
        let Some(listed) = (readable.list)(caller, page).await? else {
            (index, page) = (index + 1, 1);
            continue;
        };
        let next = if page < listed.last_page {
            Some((readable.collection, page + 1))
        } else {
            readables.get(index + 1).map(|next| (next.collection, 1))
        };
        let resources: Vec<Value> = listed
            .records
            .into_iter()
            .map(|(id, name)| json!({ "uri": uri(readable.collection, id), "name": name, "mimeType": JSON }))
            .collect();
        let mut answer = json!({ "resources": resources });
        if let Some((collection, page)) = next {
            answer["nextCursor"] = json!(format!("{collection}:{page}"));
        }
        return Ok(Some(answer));
    }
    Ok(Some(json!({ "resources": [] })))
}

/// The record at an address, or `None` when the address is not one of ours.
pub(super) async fn read<C>(readables: &[Readable<C>], caller: &C, address: &str) -> laravel::Result<Option<Value>> {
    let Some((collection, id)) = address.strip_prefix("app://").and_then(|path| path.split_once('/')) else {
        return Ok(None);
    };
    let (Some(readable), Ok(id)) = (
        readables.iter().find(|readable| readable.collection == collection),
        id.parse::<Uuid>(),
    ) else {
        return Ok(None);
    };
    let record = (readable.read)(caller, id).await?;
    Ok(Some(json!({
        "contents": [{ "uri": uri(collection, id), "mimeType": JSON, "text": record.to_string() }],
    })))
}

fn uri(collection: &str, id: Uuid) -> String {
    format!("app://{collection}/{id}")
}

fn place<C>(readables: &[Readable<C>], cursor: &str) -> Option<(usize, u64)> {
    let (collection, page) = cursor.split_once(':')?;
    let index = readables
        .iter()
        .position(|readable| readable.collection == collection)?;
    Some((index, page.parse().ok().filter(|page| *page > 0)?))
}
