//! Select the OpenAPI surface before the runtime builds commands or exports a spec.

use std::collections::HashSet;

use serde_yaml::{Mapping, Value};

const METHODS: &[&str] = &[
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

fn is_alpha(value: &Value) -> bool {
    value.get("x-fern-availability").and_then(Value::as_str) == Some("alpha")
}

/// Remove alpha operations and definitions that belong exclusively to them.
/// Returns whether the document changed, so untouched spec exports can use
/// the original bytes.
pub(super) fn hide_alpha(spec: &mut Value) -> bool {
    let mut removed = Vec::new();
    for section in ["paths", "webhooks"] {
        let Some(paths) = spec.get_mut(section).and_then(Value::as_mapping_mut) else {
            continue;
        };
        paths.retain(|_, path| {
            let Some(item) = path.as_mapping_mut() else {
                return true;
            };
            let before = removed.len();
            for method in METHODS {
                if item.get(method).is_some_and(is_alpha) {
                    removed.push(item.remove(method).expect("alpha operation exists"));
                }
            }
            if removed.len() == before
                || item.contains_key("$ref")
                || METHODS.iter().any(|method| item.contains_key(method))
            {
                true
            } else {
                // An alpha-only path can have path-level parameters and metadata.
                removed.push(Value::Mapping(std::mem::take(item)));
                false
            }
        });
    }

    let metadata_removed = !removed.is_empty();
    if metadata_removed {
        prune_operation_metadata(spec, &removed);
    }
    let components_removed = prune_components(spec, &removed);
    metadata_removed || components_removed
}

fn prune_operation_metadata(spec: &mut Value, removed: &[Value]) {
    for (operation_key, metadata_key) in
        [("tags", "tags"), ("x-fern-sdk-group-name", "x-fern-groups")]
    {
        let mut hidden = HashSet::new();
        for operation in removed {
            hidden.extend(names(operation, operation_key).map(str::to_owned));
        }
        if hidden.is_empty() {
            continue;
        }
        for section in ["paths", "webhooks"] {
            if let Some(paths) = spec.get(section).and_then(Value::as_mapping) {
                for path in paths.values() {
                    for operation in METHODS.iter().filter_map(|method| path.get(*method)) {
                        for name in names(operation, operation_key) {
                            hidden.remove(name);
                        }
                    }
                }
            }
        }
        if let Some(metadata) = spec.get_mut(metadata_key) {
            if let Some(tags) = metadata.as_sequence_mut() {
                tags.retain(|tag| {
                    !tag.get("name")
                        .and_then(Value::as_str)
                        .is_some_and(|name| hidden.contains(name))
                });
            } else if let Some(groups) = metadata.as_mapping_mut() {
                groups.retain(|name, _| !name.as_str().is_some_and(|name| hidden.contains(name)));
            }
        }
    }
}

fn names<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a str> {
    let values: &[Value] = match value.get(key) {
        Some(Value::Sequence(items)) => items,
        Some(single) => std::slice::from_ref(single),
        None => &[],
    };
    values.iter().filter_map(Value::as_str)
}

type Component = (String, String);

fn component_entries(components: &Mapping) -> impl Iterator<Item = (Component, &Value)> {
    components
        .iter()
        .filter_map(|(section, entries)| Some((section.as_str()?, entries.as_mapping()?)))
        .flat_map(|(section, entries)| {
            entries.iter().filter_map(move |(name, value)| {
                Some(((section.to_owned(), name.as_str()?.to_owned()), value))
            })
        })
}

fn prune_components(spec: &mut Value, removed: &[Value]) -> bool {
    let Some(components) = spec.get("components").and_then(Value::as_mapping) else {
        return false;
    };
    let mut candidates = Vec::new();
    for value in removed {
        component_references(value, &mut candidates);
    }
    candidates.extend(
        component_entries(components)
            .filter(|(_, value)| is_alpha(value))
            .map(|(id, _)| id),
    );
    if candidates.is_empty() {
        return false;
    }
    let candidates = reachable_components(components, candidates);

    // Every independent public definition is a root too, even if it is not
    // currently referenced by a public operation.
    let mut public = Vec::new();
    for (key, value) in spec.as_mapping().into_iter().flatten() {
        if key.as_str() != Some("components") {
            component_references(value, &mut public);
        }
        if key.as_str() == Some("security") {
            security_references(value, &mut public);
        }
    }
    public.extend(
        component_entries(components)
            .filter(|(id, _)| !candidates.contains(id))
            .map(|(id, _)| id),
    );
    let public = reachable_components(components, public);

    let components = spec["components"]
        .as_mapping_mut()
        .expect("components is a mapping");
    let mut changed = false;
    for (section, entries) in components {
        if let (Some(section), Some(entries)) = (section.as_str(), entries.as_mapping_mut()) {
            entries.retain(|name, _| {
                let Some(name) = name.as_str() else {
                    return true;
                };
                let id = (section.to_owned(), name.to_owned());
                let keep = !candidates.contains(&id) || public.contains(&id);
                changed |= !keep;
                keep
            });
        }
    }
    changed
}

fn reachable_components(components: &Mapping, mut pending: Vec<Component>) -> HashSet<Component> {
    let mut visited = HashSet::new();
    while let Some(id) = pending.pop() {
        if let Some(value) = components.get(&id.0).and_then(|section| section.get(&id.1)) {
            if visited.insert(id) {
                component_references(value, &mut pending);
            }
        }
    }
    visited
}

fn component_references(value: &Value, references: &mut Vec<Component>) {
    if let Some(nodes) = value.as_sequence() {
        for node in nodes {
            component_references(node, references);
        }
    } else if let Some(map) = value.as_mapping() {
        for (key, node) in map {
            match key.as_str() {
                Some("$ref" | "$dynamicRef") => {
                    references.extend(node.as_str().and_then(component_pointer));
                }
                Some("discriminator") => {
                    if let Some(mapping) = node.get("mapping").and_then(Value::as_mapping) {
                        references.extend(mapping.values().filter_map(Value::as_str).filter_map(
                            |target| {
                                component_pointer(target).or_else(|| {
                                    (!target.contains(['/', '#', ':']))
                                        .then(|| ("schemas".into(), target.into()))
                                })
                            },
                        ));
                    }
                }
                Some("security") => security_references(node, references),
                _ => {}
            }
            component_references(node, references);
        }
    }
}

fn component_pointer(reference: &str) -> Option<Component> {
    let fragment = percent_encoding::percent_decode_str(reference.strip_prefix('#')?)
        .decode_utf8()
        .ok()?;
    let mut segments = fragment.strip_prefix("/components/")?.split('/');
    let unescape = |token: &str| token.replace("~1", "/").replace("~0", "~");
    Some((unescape(segments.next()?), unescape(segments.next()?)))
}

fn security_references(value: &Value, references: &mut Vec<Component>) {
    for requirement in value
        .as_sequence()
        .into_iter()
        .flatten()
        .filter_map(Value::as_mapping)
    {
        references.extend(
            requirement
                .keys()
                .filter_map(Value::as_str)
                .map(|name| ("securitySchemes".into(), name.into())),
        );
    }
}
