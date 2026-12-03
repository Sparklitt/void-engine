//! Personalities: every slot of the site becomes the implementation its component has in the first
//! personality of the profile's order. No randomness, no default: a profile the component cannot satisfy is an error.

use std::collections::BTreeMap;

use crate::{Id, Node, Site};

/// Why the slots could not be filled. Ids only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChooseError {
    /// The site has slots but its config names no profile.
    NoProfile,
    /// The config names a profile the constants lack.
    UnknownProfile {
        /// The profile named.
        profile: Id,
    },
    /// A slot names a component with no implementations.
    UnknownComponent {
        /// The component named.
        component: Id,
    },
    /// E23: the profile lists none of the component's personalities.
    NoPersonality {
        /// The component left without an implementation.
        component: Id,
        /// The profile that cannot pick one.
        profile: Id,
    },
}

/// Fills every slot of every page with the implementation `profiles[config.profile]` picks.
///
/// # Errors
/// [`ChooseError`] when a slot cannot be filled.
pub fn choose(site: &mut Site, profiles: &BTreeMap<Id, Vec<Id>>) -> Result<(), ChooseError> {
    let profile = site.config.profile.clone();
    let order = match &profile {
        Some(p) => Some(
            profiles
                .get(p)
                .ok_or_else(|| ChooseError::UnknownProfile { profile: p.clone() })?,
        ),
        None => None,
    };
    let components = &site.components;
    let pick = |component: &Id| -> Result<Node, ChooseError> {
        let (profile, order) = profile.as_ref().zip(order).ok_or(ChooseError::NoProfile)?;
        let found = components.get(component).ok_or_else(|| ChooseError::UnknownComponent {
            component: component.clone(),
        })?;
        order
            .iter()
            .find_map(|p| found.get(p))
            .map(|i| Node::Component(i.component.clone()))
            .ok_or_else(|| ChooseError::NoPersonality {
                component: component.clone(),
                profile: profile.clone(),
            })
    };
    for page in site.pages.values_mut() {
        fill(&mut page.body, &pick)?;
    }
    Ok(())
}

fn fill(nodes: &mut [Node], pick: &dyn Fn(&Id) -> Result<Node, ChooseError>) -> Result<(), ChooseError> {
    for node in nodes {
        match node {
            Node::Slot(component) => {
                *node = pick(component)?;
                // The chosen implementation may hold slots of its own.
                fill(std::slice::from_mut(node), pick)?;
            }
            Node::Component(c) => {
                fill(&mut c.children, pick)?;
                for nodes in c.slots.values_mut() {
                    fill(nodes, pick)?;
                }
            }
            Node::Text(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Component, Config, Implementation, Page};

    fn id(s: &str) -> Id {
        Id::new(s).unwrap()
    }

    fn component(kind: &str) -> Component {
        Component {
            kind: id(kind),
            props: BTreeMap::new(),
            children: vec![],
            slots: BTreeMap::new(),
            name: None,
            on: BTreeMap::new(),
            view: None,
        }
    }

    /// A site whose home page holds the slot `hero`, implemented as `plain` and `terminal`.
    fn site(profile: Option<&str>) -> Site {
        let implementations =
            [("plain", "one", "hero-plain"), ("terminal", "two", "hero-term")].map(|(p, stage, kind)| {
                let i = Implementation {
                    stage: id(stage),
                    component: component(kind),
                };
                (id(p), i)
            });
        Site {
            routes: vec![],
            pages: [(
                id("home"),
                Page {
                    title: crate::MessageRef {
                        id: id("t"),
                        args: BTreeMap::new(),
                    },
                    body: vec![Node::Slot(id("hero"))],
                },
            )]
            .into(),
            tokens: BTreeMap::new(),
            themed: BTreeMap::new(),
            config: Config {
                theme: id("void"),
                profile: profile.map(id),
                not_found: None,
                libraries: vec![],
                endpoints: BTreeMap::new(),
            },
            icons: BTreeMap::new(),
            log: vec![],
            logs: BTreeMap::new(),
            components: [(id("hero"), implementations.into())].into(),
            contracts: BTreeMap::new(),
        }
    }

    fn profiles() -> BTreeMap<Id, Vec<Id>> {
        [
            ("classic", vec!["plain"]),
            ("chaos", vec!["terminal", "plain"]),
            ("weird", vec!["pixel"]),
        ]
        .map(|(k, v)| (id(k), v.into_iter().map(id).collect()))
        .into()
    }

    fn body(site: &Site) -> &[Node] {
        &site.pages[&id("home")].body
    }

    #[test]
    fn the_first_personality_of_the_profile_wins() {
        for (profile, kind) in [("classic", "hero-plain"), ("chaos", "hero-term")] {
            let mut s = site(Some(profile));
            choose(&mut s, &profiles()).unwrap();
            assert_eq!(body(&s), [Node::Component(component(kind))]);
        }
    }

    /// E23: the profile names no personality the component has.
    #[test]
    fn a_profile_the_component_cannot_meet_fails_naming_both() {
        let mut s = site(Some("weird"));
        assert_eq!(
            choose(&mut s, &profiles()),
            Err(ChooseError::NoPersonality {
                component: id("hero"),
                profile: id("weird")
            })
        );
    }

    #[test]
    fn slots_without_a_known_profile_are_refused() {
        assert_eq!(choose(&mut site(None), &profiles()), Err(ChooseError::NoProfile));
        assert_eq!(
            choose(&mut site(Some("lost")), &profiles()),
            Err(ChooseError::UnknownProfile { profile: id("lost") })
        );
        let mut s = site(Some("classic"));
        s.components.clear();
        assert_eq!(
            choose(&mut s, &profiles()),
            Err(ChooseError::UnknownComponent { component: id("hero") })
        );
    }

    #[test]
    fn a_site_without_slots_needs_no_profile() {
        let mut s = site(None);
        s.pages.get_mut(&id("home")).unwrap().body.clear();
        assert_eq!(choose(&mut s, &profiles()), Ok(()));
    }
}
