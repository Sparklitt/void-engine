//! Collections: data items a site keeps as files, shown by a list component's view at build time,
//! filtered, sorted and cut into pages, each page its own route with links to the one before and after. Pure: the
//! build reads the files and hands their items here.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::behaviour::{prop, role};
use crate::{Arg, Component, Id, MessageRef, Node, Page, Prop, Route, Site};

/// A collection as its file holds it: items of named fields, every item with the same names.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    /// The items, in the file's order (the order a view keeps when it sorts nothing, and for ties).
    pub items: Vec<BTreeMap<String, Arg>>,
}

/// What a list shows of a collection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// The collection, by its file's name.
    pub collection: Id,
    /// Only the items whose fields equal all of these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filter: Vec<Filter>,
    /// The order, by one whole-number or money field; ties keep the file's order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    /// At most this many items a page; the rest go to the pages after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    /// The links between those pages: given exactly when the view has a page size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pager: Option<Pager>,
}

/// One condition of a view: the item's `field` equals `equals`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    /// The field.
    pub field: String,
    /// The value it must hold.
    pub equals: Arg,
}

/// The order of a view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sort {
    /// The field, a whole number or money.
    pub field: String,
    /// Largest first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub descending: bool,
}

/// The links of a paged view: a link component of `kind` holding the message `previous` or `next`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pager {
    /// The link's component kind (its contract takes a `to` route and a text child).
    pub kind: Id,
    /// The words of the link to the page before.
    pub previous: Id,
    /// The words of the link to the page after.
    pub next: Id,
}

/// Why a view cannot be shown. Ids, field names and positions only, never a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollectionError {
    /// The view names a collection the site has no file for.
    Unknown {
        /// The collection.
        collection: Id,
    },
    /// An item's field names differ from the first item's, or a field holds a data field of its own.
    Item {
        /// The collection.
        collection: Id,
        /// The item, from 0.
        item: usize,
    },
    /// More items than `budgets.collection_items`.
    TooMany {
        /// The collection.
        collection: Id,
    },
    /// A filter, a sort or the list's template names a field the items lack.
    Field {
        /// The collection.
        collection: Id,
        /// The field.
        field: String,
    },
    /// A sort field that is no whole number or money, or money in two currencies.
    Sort {
        /// The collection.
        collection: Id,
        /// The field.
        field: String,
    },
    /// A view on a component whose contract is no list with a template slot.
    NotAList {
        /// The component's kind.
        kind: Id,
    },
    /// A page size of zero, a page size without a pager or a pager without one, two paged views on one page, or a
    /// paged view on a page without a route.
    Paging {
        /// The page.
        page: Id,
    },
    /// A page the paging would add already exists, by id or by path.
    Taken {
        /// The page it would add.
        page: Id,
    },
}

/// Fills every list with a view from `collections`, adding the pages a paged view needs after its own, and drops the
/// views: the site that leaves holds lists of items, as a site without collections would.
///
/// # Errors
/// The first [`CollectionError`], by page id order.
pub fn expand(
    site: &mut Site,
    collections: &BTreeMap<Id, Collection>,
    max_items: usize,
) -> Result<(), CollectionError> {
    for (id, c) in collections {
        check_items(id, c, max_items)?;
    }
    let ids: Vec<Id> = site.pages.keys().cloned().collect();
    for id in ids {
        let Some(original) = site.pages.get(&id).cloned() else {
            continue;
        };
        let mut total = None;
        let mut page = original.clone();
        fill(site, collections, &id, &mut page.body, 1, &mut total)?;
        site.pages.insert(id.clone(), page);
        if let Some(total) = total {
            add_pages(site, collections, &id, &original, total)?;
        }
    }
    Ok(())
}

fn check_items(id: &Id, c: &Collection, max_items: usize) -> Result<(), CollectionError> {
    if c.items.len() > max_items {
        return Err(CollectionError::TooMany { collection: id.clone() });
    }
    let first: Vec<&String> = c.items.first().map(|i| i.keys().collect()).unwrap_or_default();
    for (n, item) in c.items.iter().enumerate() {
        let same = item.keys().eq(first.iter().copied());
        if !same || item.values().any(|a| matches!(a, Arg::Field(_))) {
            return Err(CollectionError::Item {
                collection: id.clone(),
                item: n,
            });
        }
    }
    Ok(())
}

/// Fills each view in `nodes`, depth first, as page `number` of `page` shows it; a paged view sets `total`.
fn fill(
    site: &Site,
    collections: &BTreeMap<Id, Collection>,
    page: &Id,
    nodes: &mut Vec<Node>,
    number: usize,
    total: &mut Option<usize>,
) -> Result<(), CollectionError> {
    let mut at = 0;
    while at < nodes.len() {
        let mut links = Vec::new();
        if let Some(Node::Component(c)) = nodes.get_mut(at) {
            fill(site, collections, page, &mut c.children, number, total)?;
            for slot in c.slots.values_mut() {
                fill(site, collections, page, slot, number, total)?;
            }
            if let Some(view) = c.view.take() {
                let pages = show(site, collections, c, &view)?;
                links = place(page, &view, pages, c, number, total)?;
            }
        }
        at += 1;
        let n = links.len();
        nodes.splice(at..at, links);
        at += n;
    }
    Ok(())
}

/// Puts page `number`'s items in `list`; returns the links to place after it, to the pages before and after.
fn place(
    page: &Id,
    view: &View,
    pages: Vec<Vec<Node>>,
    list: &mut Component,
    number: usize,
    total: &mut Option<usize>,
) -> Result<Vec<Node>, CollectionError> {
    let mut links = Vec::new();
    match (view.page_size, &view.pager) {
        (None, None) => list.children = pages.into_iter().flatten().collect(),
        (Some(n), Some(between)) if n > 0 && total.is_none() => {
            let count = pages.len();
            *total = Some(count);
            list.children = pages.into_iter().nth(number - 1).unwrap_or_default();
            if number > 1 {
                links.push(link(&between.kind, &between.previous, &numbered(page, number - 1)));
            }
            if number < count {
                links.push(link(&between.kind, &between.next, &numbered(page, number + 1)));
            }
        }
        _ => return Err(CollectionError::Paging { page: page.clone() }),
    }
    Ok(links)
}

/// The items of `view` as list children, cut into pages of `page_size` items (one page when it has none).
fn show(
    site: &Site,
    collections: &BTreeMap<Id, Collection>,
    list: &Component,
    view: &View,
) -> Result<Vec<Vec<Node>>, CollectionError> {
    let not_a_list = || CollectionError::NotAList {
        kind: list.kind.clone(),
    };
    let contract = site.contracts.get(&list.kind).ok_or_else(not_a_list)?;
    let template = contract
        .slots
        .iter()
        .find(|(_, s)| s.template)
        .and_then(|(name, _)| list.slots.get(name))
        .filter(|_| contract.role.as_str() == role::LIST)
        .ok_or_else(not_a_list)?;
    let collection = collections
        .get(&view.collection)
        .ok_or_else(|| CollectionError::Unknown {
            collection: view.collection.clone(),
        })?;
    let field = |name: &str| CollectionError::Field {
        collection: view.collection.clone(),
        field: name.to_owned(),
    };
    let items = chosen(collection, view)?;
    let mut each = Vec::new();
    for item in items {
        let nodes: Vec<Node> = template
            .iter()
            .map(|node| instance(node, item))
            .collect::<Result<_, _>>()
            .map_err(|f| field(&f))?;
        each.push(nodes);
    }
    let per_page = view
        .page_size
        .map_or(each.len(), |n| usize::try_from(n).unwrap_or(usize::MAX))
        .max(1);
    let mut pages: Vec<Vec<Node>> = each.chunks(per_page).map(<[Vec<Node>]>::concat).collect();
    if pages.is_empty() {
        pages.push(Vec::new());
    }
    Ok(pages)
}

/// The items of `collection` that pass the view's filters, in its order.
fn chosen<'a>(collection: &'a Collection, view: &View) -> Result<Vec<&'a BTreeMap<String, Arg>>, CollectionError> {
    let field = |name: &str| CollectionError::Field {
        collection: view.collection.clone(),
        field: name.to_owned(),
    };
    if let Some(first) = collection.items.first() {
        let named = view.filter.iter().map(|f| &f.field);
        if let Some(f) = named
            .chain(view.sort.iter().map(|s| &s.field))
            .find(|f| !first.contains_key(*f))
        {
            return Err(field(f));
        }
    }
    let mut items: Vec<&BTreeMap<String, Arg>> = collection
        .items
        .iter()
        .filter(|item| view.filter.iter().all(|f| item.get(&f.field) == Some(&f.equals)))
        .collect();
    if let Some(sort) = &view.sort {
        items = sorted(items, sort).ok_or_else(|| CollectionError::Sort {
            collection: view.collection.clone(),
            field: sort.field.clone(),
        })?;
    }
    Ok(items)
}

/// `items` in the order of `sort`, ties in their own order; `None` when a key is no whole number or money, or money
/// comes in two currencies.
fn sorted<'a>(items: Vec<&'a BTreeMap<String, Arg>>, sort: &Sort) -> Option<Vec<&'a BTreeMap<String, Arg>>> {
    let mut keyed = Vec::new();
    for item in items {
        let key = match item.get(&sort.field)? {
            Arg::Int(n) => (None, *n),
            Arg::Money(m) => (Some(&m.currency), m.minor),
            _ => return None,
        };
        keyed.push((key, item));
    }
    if keyed.windows(2).any(|w| w[0].0.0 != w[1].0.0) {
        return None;
    }
    if sort.descending {
        keyed.sort_by_key(|((_, n), _)| std::cmp::Reverse(*n));
    } else {
        keyed.sort_by_key(|((_, n), _)| *n);
    }
    Some(keyed.into_iter().map(|(_, item)| item).collect())
}

/// `node` with every data field replaced by the item's value; the name of a field the item lacks otherwise.
fn instance(node: &Node, item: &BTreeMap<String, Arg>) -> Result<Node, String> {
    Ok(match node {
        Node::Text(m) => Node::Text(message(m, item)?),
        Node::Slot(s) => Node::Slot(s.clone()),
        Node::Component(c) => {
            let mut c = c.clone();
            for p in c.props.values_mut() {
                if let Prop::Message(m) = p {
                    *m = message(m, item)?;
                }
            }
            c.children = c.children.iter().map(|n| instance(n, item)).collect::<Result<_, _>>()?;
            for slot in c.slots.values_mut() {
                *slot = slot.iter().map(|n| instance(n, item)).collect::<Result<_, _>>()?;
            }
            Node::Component(c)
        }
    })
}

fn message(m: &MessageRef, item: &BTreeMap<String, Arg>) -> Result<MessageRef, String> {
    let mut m = m.clone();
    for arg in m.args.values_mut() {
        if let Arg::Field(name) = arg {
            *arg = item.get(name.as_str()).cloned().ok_or_else(|| name.clone())?;
        }
    }
    Ok(m)
}

/// The id of page `n` of `page`: the page itself, then `<page>-<n>` from 2.
fn numbered(page: &Id, n: usize) -> Id {
    if n <= 1 {
        return page.clone();
    }
    Id::new(&format!("{}-{n}", page.as_str())).unwrap_or_else(|_| page.clone())
}

/// A link of `kind` to `to` holding the message `words`.
fn link(kind: &Id, words: &Id, to: &Id) -> Node {
    Node::Component(Component {
        kind: kind.clone(),
        props: BTreeMap::from([(prop::TO.to_owned(), Prop::Route(to.clone()))]),
        children: vec![Node::Text(MessageRef {
            id: words.clone(),
            args: BTreeMap::new(),
        })],
        slots: BTreeMap::new(),
        name: None,
        on: BTreeMap::new(),
        view: None,
    })
}

/// Adds pages 2 to `total` of `id`: each the page as written with its own items and links, routed under the page's
/// path (`/shop/` then `/shop/2/`), in order after it.
fn add_pages(
    site: &mut Site,
    collections: &BTreeMap<Id, Collection>,
    id: &Id,
    original: &Page,
    total: usize,
) -> Result<(), CollectionError> {
    let paging = || CollectionError::Paging { page: id.clone() };
    let at = site.routes.iter().position(|r| &r.page == id).ok_or_else(paging)?;
    let path = site.routes.get(at).ok_or_else(paging)?.path.clone();
    for n in 2..=total {
        let new = numbered(id, n);
        let route = format!("{path}{n}/");
        if new == *id || site.pages.contains_key(&new) || site.routes.iter().any(|r| r.path == route) {
            return Err(CollectionError::Taken { page: new });
        }
        let mut page = original.clone();
        let mut again = None;
        fill(site, collections, id, &mut page.body, n, &mut again)?;
        site.pages.insert(new.clone(), page);
        site.routes.insert(at + n - 1, Route { page: new, path: route });
    }
    Ok(())
}
