//! Collections shown by a list's view (E147 to E152), on the CUE example: its list `news` (body 3)
//! with the template `item` holding `news-line` with the fields `title` and `count`, and the link kind `home`.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use void_ir::collection::{Collection, CollectionError, expand};
use void_ir::{Arg, Id, Node, Site};

const FIXTURE: &str = include_str!("fixtures/site.json");
/// Far above what the tests hold.
const MAX: usize = 100;

#[expect(clippy::expect_used, reason = "a test helper: a broken fixture should stop the test")]
fn site(view: &Value, change: impl FnOnce(&mut Value)) -> Site {
    let mut value: Value = serde_json::from_str(FIXTURE).expect("the fixture is JSON");
    value["pages"]["home"]["body"][3]["component"]["view"] = view.clone();
    change(&mut value);
    serde_json::from_value(value).expect("still a site")
}

#[expect(clippy::expect_used, reason = "a test helper: the tests pass valid ids")]
fn id(s: &str) -> Id {
    Id::new(s).expect("an id")
}

/// The collection `news`: item `n` has the title `hero-cat` and the count in `counts`.
#[expect(clippy::expect_used, reason = "a test helper: the items are valid")]
fn news(counts: &[i64]) -> BTreeMap<Id, Collection> {
    let items: Vec<Value> = counts
        .iter()
        .map(|n| json!({"title": {"message": "hero-cat"}, "count": {"int": n}}))
        .collect();
    let c = serde_json::from_value(json!({ "items": items })).expect("a collection");
    BTreeMap::from([(id("news"), c)])
}

/// The counts the list on `page` shows, in order.
fn counts(site: &Site, page: &str) -> Vec<i64> {
    let Some(Node::Component(list)) = site.pages.get(&id(page)).and_then(|p| p.body.get(3)) else {
        return Vec::new();
    };
    list.children
        .iter()
        .filter_map(|item| match item {
            Node::Component(c) => match c.children.first() {
                Some(Node::Text(m)) => match m.args.get("count") {
                    Some(Arg::Int(n)) => Some(*n),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// The link after the list on `page`, by place: where it goes and its words.
fn links(site: &Site, page: &str) -> Vec<(String, String)> {
    let body = site.pages.get(&id(page)).map(|p| p.body.clone()).unwrap_or_default();
    body.iter()
        .skip(4)
        .filter_map(|n| match n {
            Node::Component(c) if c.kind.as_str() == "home" => {
                let to = match c.props.get("to") {
                    Some(void_ir::Prop::Route(r)) => r.as_str().to_owned(),
                    _ => String::new(),
                };
                let words = match c.children.first() {
                    Some(Node::Text(m)) => m.id.as_str().to_owned(),
                    _ => String::new(),
                };
                Some((to, words))
            }
            _ => None,
        })
        .collect()
}

fn pager() -> Value {
    json!({"kind": "home", "previous": "error-title", "next": "error-line"})
}

/// E147: a view fills its list with one item per data item, the template's fields replaced, and leaves no view.
#[test]
fn a_view_fills_its_list() {
    let mut s = site(&json!({"collection": "news"}), |_| {});
    assert_eq!(expand(&mut s, &news(&[3, 1, 2]), MAX), Ok(()));
    assert_eq!(counts(&s, "home"), [3, 1, 2]);
    let Some(Node::Component(list)) = s.pages[&id("home")].body.get(3) else {
        unreachable!("the example's list")
    };
    assert_eq!(list.view, None);
    assert!(list.slots.contains_key("item"), "the template stays for the runtime");
    let Some(Node::Component(item)) = list.children.first() else {
        unreachable!("an item")
    };
    let Some(Node::Text(m)) = item.children.first() else {
        unreachable!("its text")
    };
    assert_eq!(m.args.get("title"), Some(&Arg::Message(id("hero-cat"))));
    assert_eq!(void_ir::check(&s), Ok(()));
}

/// E148: filters keep the items equal on every one; a sort orders by a whole number, ties in the file's order.
#[test]
fn filters_and_sorts() {
    let mut s = site(
        &json!({"collection": "news", "filter": [{"field": "title", "equals": {"message": "hero-cat"}}],
                "sort": {"field": "count", "descending": true}}),
        |_| {},
    );
    assert_eq!(expand(&mut s, &news(&[1, 3, 2, 3]), MAX), Ok(()));
    assert_eq!(counts(&s, "home"), [3, 3, 2, 1]);
    let mut s = site(
        &json!({"collection": "news", "filter": [{"field": "count", "equals": {"int": 2}}]}),
        |_| {},
    );
    assert_eq!(expand(&mut s, &news(&[1, 2, 3, 2]), MAX), Ok(()));
    assert_eq!(counts(&s, "home"), [2, 2]);
    let mut s = site(&json!({"collection": "news", "sort": {"field": "count"}}), |_| {});
    assert_eq!(expand(&mut s, &news(&[]), MAX), Ok(()));
    assert_eq!(counts(&s, "home"), Vec::<i64>::new());
}

/// E149: a paged view cuts its items into pages `home`, `home-2`, `home-3` at `/`, `/2/`, `/3/`, each with links to
/// the pages before and after it, placed after the list.
#[test]
fn a_paged_view_adds_pages() {
    let view = json!({"collection": "news", "page_size": 2, "pager": pager()});
    let mut s = site(&view, |_| {});
    assert_eq!(expand(&mut s, &news(&[1, 2, 3, 4, 5]), MAX), Ok(()));
    let routes: Vec<(&str, &str)> = s.routes.iter().map(|r| (r.page.as_str(), r.path.as_str())).collect();
    assert_eq!(
        routes,
        [
            ("home", "/"),
            ("home-2", "/2/"),
            ("home-3", "/3/"),
            ("missing", "/not-found/")
        ]
    );
    assert_eq!(counts(&s, "home"), [1, 2]);
    assert_eq!(counts(&s, "home-2"), [3, 4]);
    assert_eq!(counts(&s, "home-3"), [5]);
    let to = |page: &str, words: &str| (page.to_owned(), words.to_owned());
    assert_eq!(links(&s, "home"), [to("home-2", "error-line")]);
    assert_eq!(
        links(&s, "home-2"),
        [to("home", "error-title"), to("home-3", "error-line")]
    );
    assert_eq!(links(&s, "home-3"), [to("home-2", "error-title")]);
    assert_eq!(void_ir::check(&s), Ok(()));
    let mut s = site(&view, |_| {});
    assert_eq!(expand(&mut s, &news(&[1, 2]), MAX), Ok(()));
    assert_eq!(s.routes.len(), 2, "one page of items adds no page");
    assert_eq!(links(&s, "home"), []);
}

/// E150: data that does not fit: items with different fields, a data field in an item, more than the budget.
#[test]
fn data_that_does_not_fit_is_refused() {
    let mut odd = news(&[1, 2]);
    if let Some(c) = odd.get_mut(&id("news")) {
        c.items[1].remove("title");
    }
    let mut s = site(&json!({"collection": "news"}), |_| {});
    let item = |item| {
        Err(CollectionError::Item {
            collection: id("news"),
            item,
        })
    };
    assert_eq!(expand(&mut s, &odd, MAX), item(1));
    let mut odd = news(&[1]);
    if let Some(c) = odd.get_mut(&id("news")) {
        c.items[0].insert("count".into(), Arg::Field("count".into()));
    }
    assert_eq!(expand(&mut s, &odd, MAX), item(0));
    assert_eq!(
        expand(&mut s, &news(&[1, 2, 3]), 2),
        Err(CollectionError::TooMany { collection: id("news") })
    );
}

/// E151: a view the build cannot show: an unknown collection, a field the items lack, a sort on words, a view on a
/// component that is no list.
#[test]
fn a_view_that_cannot_be_shown_is_refused() {
    let refused = |view: Value| {
        let mut s = site(&view, |_| {});
        expand(&mut s, &news(&[1]), MAX)
    };
    assert_eq!(
        refused(json!({"collection": "stock"})),
        Err(CollectionError::Unknown {
            collection: id("stock")
        })
    );
    let field = |f: &str| {
        Err(CollectionError::Field {
            collection: id("news"),
            field: f.into(),
        })
    };
    assert_eq!(
        refused(json!({"collection": "news", "sort": {"field": "price"}})),
        field("price")
    );
    assert_eq!(
        refused(json!({"collection": "news", "filter": [{"field": "price", "equals": {"int": 1}}]})),
        field("price")
    );
    assert_eq!(
        refused(json!({"collection": "news", "sort": {"field": "title"}})),
        Err(CollectionError::Sort {
            collection: id("news"),
            field: "title".into()
        })
    );
    let mut s = site(&Value::Null, |v| {
        v["pages"]["home"]["body"][0]["component"]["view"] = json!({"collection": "news"});
    });
    assert_eq!(
        expand(&mut s, &news(&[1]), MAX),
        Err(CollectionError::NotAList { kind: id("hero") })
    );
}

/// E152: paging that cannot work: a size of zero, a size without a pager or a pager without a size, two paged views
/// on a page, a page without a route, and a page the paging would add that exists.
#[test]
fn paging_that_cannot_work_is_refused() {
    let paging = |page: &str| Err(CollectionError::Paging { page: id(page) });
    for view in [
        json!({"collection": "news", "page_size": 0, "pager": pager()}),
        json!({"collection": "news", "page_size": 2}),
        json!({"collection": "news", "pager": pager()}),
    ] {
        let mut s = site(&view, |_| {});
        assert_eq!(expand(&mut s, &news(&[1, 2, 3]), MAX), paging("home"));
    }
    let view = json!({"collection": "news", "page_size": 1, "pager": pager()});
    let mut s = site(&view, |v| {
        let list = v["pages"]["home"]["body"][3].clone();
        v["pages"]["home"]["body"]
            .as_array_mut()
            .unwrap_or_else(|| unreachable!("a body"))
            .push(list);
    });
    assert_eq!(expand(&mut s, &news(&[1, 2, 3]), MAX), paging("home"));
    let mut s = site(&view, |v| {
        v["routes"] = json!([{"page": "missing", "path": "/not-found/"}]);
    });
    assert_eq!(expand(&mut s, &news(&[1, 2]), MAX), paging("home"));
    let mut s = site(&view, |v| {
        v["routes"] = json!([{"page": "home", "path": "/"}, {"page": "missing", "path": "/2/"}]);
    });
    assert_eq!(
        expand(&mut s, &news(&[1, 2]), MAX),
        Err(CollectionError::Taken { page: id("home-2") })
    );
}
