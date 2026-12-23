//! Saving an opened IFCX file without losing anything in it
//! (`architecture/saving-and-merging.md`).
//!
//! A tool knows only its own part of a file. [`save`] therefore compares three things: the file as it was opened, what
//! the tool would have written right after opening it (`base`), and what it writes now (`ours`). Only where `ours`
//! differs from `base` did the user change something, and only that changes in the file. The rest keeps the text it had:
//! data of other software, fields of a newer version, the order of the keys and every digit of a number.
//!
//! [`save_onto`] does the same when someone else saved the file in the meantime: the changes of the user go onto what is
//! there now, and it refuses when both changed the same place.
//!
//! Both work on text and [`Value`]s, so a tool needs no particular document type. The file goes in as text because a
//! number that was parsed has already lost its digits.
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

/// Why nothing may be written.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SaveError {
    #[error("Not an IFCX file: {0}")]
    NotIfcx(String),
    /// Elements of this list cannot be matched with those of the tool, so data the tool does not know could be lost.
    #[error("Nothing was saved. In the list {0} it is not clear which element of the file belongs to which change.")]
    Unclear(String),
    /// Someone else changed these places in the meantime, and so did the user.
    #[error("Nothing was saved. Someone else changed the same place in this file: {}.", .0.join(", "))]
    Clash(Vec<String>),
}

fn not_ifcx(error: impl ToString) -> SaveError {
    SaveError::NotIfcx(error.to_string())
}

/// The parts of a node that hold one entry per name.
const SECTIONS: [&str; 3] = ["children", "inherits", "attributes"];

/// The keys of an object with the text of their values, in the order of the file.
struct Fields<'a>(Vec<(String, &'a RawValue)>);

impl<'de: 'a, 'a> Deserialize<'de> for Fields<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Keys;
        impl<'de> Visitor<'de> for Keys {
            type Value = Fields<'de>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut fields = Vec::new();
                while let Some(key) = map.next_key::<String>()? {
                    fields.push((key, map.next_value::<&'de RawValue>()?));
                }
                Ok(Fields(fields))
            }
        }
        deserializer.deserialize_map(Keys)
    }
}

fn fields(raw: &RawValue) -> Option<Vec<(String, &RawValue)>> {
    serde_json::from_str::<Fields>(raw.get()).ok().map(|f| f.0)
}

fn elements(raw: &RawValue) -> Option<Vec<&RawValue>> {
    serde_json::from_str(raw.get()).ok()
}

/// A piece of the file to write: text of the opened file, a value of the tool, or a mix of both.
enum Out<'a> {
    Kept(&'a RawValue),
    New(Value),
    Object(Vec<(String, Out<'a>)>),
    Array(Vec<Out<'a>>),
    /// The list as the tool has it. Which element of the file belongs to which of these cannot be seen, and there is
    /// something in the file that the tool does not show.
    Unclear(Value),
}

impl Out<'_> {
    /// The place of the first list that is not clear.
    fn unclear(&self) -> Option<String> {
        let at = |name: &str, place: String| match place.is_empty() {
            true => name.to_string(),
            false => format!("{name}/{place}"),
        };
        match self {
            Out::Kept(_) | Out::New(_) => None,
            Out::Unclear(_) => Some(String::new()),
            Out::Object(all) => all
                .iter()
                .find_map(|(key, value)| Some(at(key, value.unclear()?))),
            Out::Array(all) => all
                .iter()
                .enumerate()
                .find_map(|(i, value)| Some(at(&i.to_string(), value.unclear()?))),
        }
    }

    /// The same in the nodes of a file, with the path of the node instead of its place.
    fn unclear_node(&self) -> Option<String> {
        let Out::Array(nodes) = self else { return None };
        nodes.iter().find_map(|node| {
            let Out::Object(parts) = node else {
                return None;
            };
            let place = parts.iter().find_map(|(_, part)| part.unclear())?;
            let path = parts.iter().find_map(|(key, value)| match value {
                Out::Kept(raw) if key == "path" => serde_json::from_str::<String>(raw.get()).ok(),
                _ => None,
            })?;
            Some(format!("{path}/{place}"))
        })
    }

    fn write(&self, depth: usize, text: &mut String) {
        let line = |text: &mut String, depth: usize| {
            text.push('\n');
            text.extend(std::iter::repeat_n("  ", depth));
        };
        match self {
            Out::Kept(raw) => text.push_str(raw.get()),
            // A line break inside a string is written as \n, so every real one is of the layout.
            Out::New(value) | Out::Unclear(value) => text.push_str(
                &serde_json::to_string_pretty(value)
                    .unwrap_or_default()
                    .replace('\n', &format!("\n{}", "  ".repeat(depth))),
            ),
            Out::Object(all) if all.is_empty() => text.push_str("{}"),
            Out::Array(all) if all.is_empty() => text.push_str("[]"),
            Out::Object(all) => {
                text.push('{');
                for (i, (key, value)) in all.iter().enumerate() {
                    text.push_str(if i > 0 { "," } else { "" });
                    line(text, depth + 1);
                    text.push_str(&Value::from(key.as_str()).to_string());
                    text.push_str(": ");
                    value.write(depth + 1, text);
                }
                line(text, depth);
                text.push('}');
            }
            Out::Array(all) => {
                text.push('[');
                for (i, value) in all.iter().enumerate() {
                    text.push_str(if i > 0 { "," } else { "" });
                    line(text, depth + 1);
                    value.write(depth + 1, text);
                }
                line(text, depth);
                text.push(']');
            }
        }
    }
}

/// The text of the file to save: `opened` with what the user changed since. `base` is what the tool would have written
/// right after opening, `ours` what it writes now; both without anything of other software.
///
/// What is the same in both and not in the file, such as a default of the tool, stays out of it: written down, it could
/// go over a value from another layer.
pub fn save(opened: &str, base: &Value, ours: &Value) -> Result<String, SaveError> {
    write(opened, base, ours, false, None)
}

/// The same for a new file next to the opened one. Where [`save`] gives [`SaveError::Unclear`], this writes the list as
/// the tool has it: nothing is lost, because the opened file still holds the rest. So the work of the user can always
/// be saved.
pub fn save_copy(opened: &str, base: &Value, ours: &Value) -> Result<String, SaveError> {
    write(opened, base, ours, true, None)
}

/// `order` is that of the imports, when someone else changed those too.
fn write(
    opened: &str,
    base: &Value,
    ours: &Value,
    copy: bool,
    order: Option<Vec<String>>,
) -> Result<String, SaveError> {
    if equal(base, ours) {
        return Ok(opened.to_string());
    }
    let (mark, body) = match opened.strip_prefix('\u{feff}') {
        Some(body) => ("\u{feff}", body),
        None => ("", opened),
    };
    let file: &RawValue = serde_json::from_str(body).map_err(not_ifcx)?;
    let theirs = serde_json::from_str::<Fields>(file.get())
        .map_err(not_ifcx)?
        .0;
    let part = |name: &str| {
        theirs
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, raw)| *raw)
    };
    let (mut base, mut ours) = (base.clone(), ours.clone());
    let (nodes_before, nodes_now) = (
        one_per_path(base["data"].take()),
        one_per_path(ours["data"].take()),
    );
    // An attribute that is written now needs its schema in the file, also when the tool always has that schema.
    let known = part("schemas").and_then(fields).unwrap_or_default();
    let before: HashMap<&str, &Value> = nodes_before.iter().map(|n| (path(n), n)).collect();
    let written: HashSet<&String> = nodes_now
        .iter()
        .flat_map(|n| {
            let old = before.get(path(n)).map(|n| &n["attributes"]);
            let all = n["attributes"].as_object().into_iter().flatten();
            all.filter(move |(name, now)| old.and_then(|o| o.get(name)) != Some(now))
        })
        .map(|(name, _)| name)
        .collect();
    if let (Some(old), Some(new)) = (
        base.get_mut("schemas").and_then(Value::as_object_mut),
        ours.get_mut("schemas").and_then(Value::as_object_mut),
    ) {
        new.retain(|name, now| {
            known.iter().any(|(key, _)| key == name)
                || written.contains(name)
                || old.get(name) != Some(now)
        });
        old.retain(|name, _| known.iter().any(|(key, _)| key == name));
    }
    let mut merged = object(
        Some(&base),
        &theirs,
        ours.as_object()
            .ok_or_else(|| not_ifcx("the tool wrote no object"))?,
    );
    let mut put = |name: &str, list: Vec<_>| match merged.iter().rposition(|(key, _)| key == name) {
        Some(place) => merged[place].1 = Out::Array(list),
        None => merged.push((name.into(), Out::Array(list))),
    };
    // `data` is a list, but every node in it has a path: those are matched by path instead of by place.
    let data = match part("data") {
        Some(data) => elements(data).ok_or_else(|| not_ifcx("data is not a list"))?,
        None => Vec::new(),
    };
    put("data", nodes(&nodes_before, &data, &nodes_now));
    // `imports` is a list too, of files that several tools add to: only what the tool changed in it changes.
    if !equal(&base["imports"], &ours["imports"]) {
        let list = match part("imports") {
            Some(list) => elements(list).ok_or_else(|| not_ifcx("imports is not a list"))?,
            None => Vec::new(),
        };
        put(
            "imports",
            imports(&base["imports"], &list, &ours["imports"], order),
        );
    }
    if !copy {
        let place = merged.iter().find_map(|(key, value)| match key.as_str() {
            "data" => value.unclear_node(),
            _ => Some(format!("{key}/{}", value.unclear()?)),
        });
        if let Some(place) = place {
            return Err(SaveError::Unclear(place.trim_end_matches('/').to_string()));
        }
    }
    let mut text = mark.to_string();
    Out::Object(merged).write(0, &mut text);
    if opened.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

/// The nodes a tool writes, with those of one path put together as IFCX does: the last value of a name counts.
fn one_per_path(nodes: Value) -> Vec<Value> {
    let Value::Array(nodes) = nodes else {
        return Vec::new();
    };
    let mut places: HashMap<String, usize> = HashMap::new();
    let mut out: Vec<Value> = Vec::new();
    for node in nodes {
        let place = *places.entry(path(&node).to_string()).or_insert(out.len());
        if place == out.len() {
            out.push(node);
            continue;
        }
        let Value::Object(node) = node else { continue };
        for (key, value) in node {
            match (
                out[place].get_mut(&key).and_then(Value::as_object_mut),
                value,
            ) {
                (Some(into), Value::Object(value)) => into.extend(value),
                (_, value) => out[place][&key] = value,
            }
        }
    }
    out
}

/// The text of the file to save when it is `current` by now, because someone else saved it after it was opened. What the
/// user changed (`base` to `ours`) goes onto that. An error names the places that both changed: then nothing may be
/// written.
///
/// An attribute is one place: 1 m that became 2 m here and 1 mm there would otherwise be 2 mm. `separate` names the
/// attributes whose fields say something each by itself; only the tool that made an attribute knows that.
///
/// The tool does not know what the others did. So what it keeps as `opened` for the next time is not this text, but that
/// of [`save`], with `ours` as `base`: then those changes are still seen as theirs.
pub fn save_onto(
    current: &str,
    opened: &str,
    base: &Value,
    ours: &Value,
    separate: &[&str],
) -> Result<String, SaveError> {
    if equal(base, ours) || current == opened {
        return save(current, base, ours);
    }
    let was: &RawValue =
        serde_json::from_str(opened.trim_start_matches('\u{feff}')).map_err(not_ifcx)?;
    let is: &RawValue =
        serde_json::from_str(current.trim_start_matches('\u{feff}')).map_err(not_ifcx)?;
    let mut ours = ours.clone();
    let mut clashes = Vec::new();
    let nodes = one_per_path(ours["data"].take());
    let order = changed_imports(was, is, &base["imports"], &mut ours, &mut clashes)?;
    if let Some(own) = ours.as_object_mut() {
        // Every field of the header and every schema is one place.
        changes("", Some(was), Some(is), Some(base), own, 1, &mut clashes);
    }
    let before = one_per_path(base["data"].clone());
    let links = new_links(&before, &nodes);
    ours["data"] = changed_nodes(was, is, &before, nodes, separate, &mut clashes)?.into();
    let merged = if clashes.is_empty() {
        write(current, base, &ours, false, order)?
    } else {
        String::new()
    };
    if clashes.is_empty() {
        // Each moved something, and together that goes round in a circle.
        let now = by_path(
            serde_json::from_str(merged.trim_start_matches('\u{feff}')).map_err(not_ifcx)?,
        )?;
        clashes = links
            .into_iter()
            .filter(|(from, _, to)| reaches(&now, to, from))
            .map(|(from, name, _)| format!("{from}/{name}"))
            .collect();
    }
    if !clashes.is_empty() {
        return Err(SaveError::Clash(clashes));
    }
    Ok(merged)
}

/// The links between objects that the tool made: from, name and to.
fn new_links(base: &[Value], ours: &[Value]) -> Vec<(String, String, String)> {
    let before: HashMap<&str, &Value> = base.iter().map(|n| (path(n), n)).collect();
    let mut out = Vec::new();
    for node in ours {
        for (name, to) in node["children"].as_object().into_iter().flatten() {
            if before.get(path(node)).and_then(|b| b["children"].get(name)) != Some(to) {
                out.extend(
                    to.as_str()
                        .map(|to| (path(node).to_string(), name.clone(), to.to_string())),
                );
            }
        }
    }
    out
}

fn text_of(raw: &RawValue) -> Option<String> {
    serde_json::from_str(raw.get()).ok()
}

/// Whether the children of `from`, or theirs, come to `to`.
fn reaches(file: &Nodes, from: &str, to: &str) -> bool {
    let mut seen = HashSet::new();
    let mut next = vec![from.to_string()];
    while let Some(at) = next.pop() {
        if at == to {
            return true;
        }
        if let Some(node) = file.get(&at) {
            if seen.insert(at) {
                next.extend(
                    node.iter()
                        .filter(|((section, _), _)| *section == "children")
                        .filter_map(|(_, raw)| text_of(raw)),
                );
            }
        }
    }
    false
}

/// The number without how it was written: 1.50, 1.5 and 15e-1 are the same.
fn number(text: &str) -> (bool, String, i64) {
    let (minus, rest) = text
        .strip_prefix('-')
        .map_or((false, text), |rest| (true, rest));
    let (digits, power) = rest.split_once(['e', 'E']).unwrap_or((rest, "0"));
    let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
    let all = format!("{whole}{part}");
    let kept = all.trim_start_matches('0').trim_end_matches('0');
    if kept.is_empty() {
        return (false, String::new(), 0);
    }
    let zeros = all.len() - all.trim_end_matches('0').len();
    (
        minus,
        kept.to_string(),
        power
            .parse::<i64>()
            .unwrap_or(i64::MAX)
            .saturating_sub(part.len() as i64)
            .saturating_add(zeros as i64),
    )
}

/// Whether two pieces of a file say the same, whatever their layout and the order of their keys.
fn same(a: &RawValue, b: &RawValue) -> bool {
    if a.get() == b.get() {
        return true;
    }
    if let (Some(a), Some(b)) = (fields(a), fields(b)) {
        let (a, b): (HashMap<_, _>, HashMap<_, _>) =
            (a.into_iter().collect(), b.into_iter().collect());
        return a.len() == b.len()
            && a.iter()
                .all(|(key, a)| b.get(key).is_some_and(|b| same(a, b)));
    }
    if let (Some(a), Some(b)) = (elements(a), elements(b)) {
        return a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b));
    }
    match (
        serde_json::from_str::<Value>(a.get()),
        serde_json::from_str::<Value>(b.get()),
    ) {
        (Ok(Value::Number(_)), Ok(Value::Number(_))) => number(a.get()) == number(b.get()),
        (Ok(x), Ok(y)) => x == y,
        // A number too large for this computer.
        _ => number(a.get()) == number(b.get()),
    }
}

/// Whether two values of the tool say the same: 0 and 0.0 do.
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, a)| b.get(key).is_some_and(|b| equal(a, b)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b))
        }
        (Value::Number(x), Value::Number(y)) => {
            x == y || number(&x.to_string()) == number(&y.to_string())
        }
        _ => a == b,
    }
}

fn equal_or_none(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => equal(a, b),
        (None, None) => true,
        _ => false,
    }
}

fn raw(value: &Value) -> Option<Box<RawValue>> {
    RawValue::from_string(value.to_string()).ok()
}

fn same_or_none(a: Option<&RawValue>, b: Option<&RawValue>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// Look at what the tool changed in an object that others changed too. What both changed goes into `clashes`; what the
/// others took away and the tool did not touch leaves `ours`, or it would come back. `deep` is how many levels of objects
/// may be put together; an object below that is one place.
fn changes(
    place: &str,
    was: Option<&RawValue>,
    is: Option<&RawValue>,
    base: Option<&Value>,
    ours: &mut Map<String, Value>,
    deep: usize,
    clashes: &mut Vec<String>,
) {
    let last = |raw: Option<&'_ RawValue>| {
        raw.and_then(fields)
            .unwrap_or_default()
            .into_iter()
            .map(|(key, raw)| (key, raw.to_owned()))
            .collect::<HashMap<_, _>>()
    };
    let (was, is) = (last(was), last(is));
    let own = base.and_then(Value::as_object);
    let keys: Vec<String> = own
        .into_iter()
        .flat_map(|b| b.keys())
        .filter(|key| !ours.contains_key(*key))
        .chain(ours.keys())
        .cloned()
        .collect();
    for key in keys {
        // `data` has its own rules (changed_nodes) and so has `imports` (save). Who saves last writes his name and the time.
        if (place.is_empty() && (key == "data" || key == "imports"))
            || (place == "header" && (key == "author" || key == "timestamp"))
        {
            continue;
        }
        let at = if place.is_empty() {
            key.clone()
        } else {
            format!("{place}/{key}")
        };
        change(
            &at,
            was.get(&key).map(|r| &**r),
            is.get(&key).map(|r| &**r),
            own.and_then(|b| b.get(&key)),
            &key,
            ours,
            deep,
            clashes,
        );
    }
}

/// The same for one value: `key` of `ours`.
fn change(
    place: &str,
    was: Option<&RawValue>,
    is: Option<&RawValue>,
    base: Option<&Value>,
    key: &str,
    ours: &mut Map<String, Value>,
    deep: usize,
    clashes: &mut Vec<String>,
) {
    if equal_or_none(base, ours.get(key)) {
        if was.is_some() && is.is_none() {
            ours.remove(key);
        }
        return;
    }
    let (shown, now) = (base.and_then(raw), ours.get(key).and_then(raw));
    // Not changed by the others, changed in the same way, or now what the user saw here already: a default that the tool
    // of the other wrote in the file, for example.
    if same_or_none(was, is)
        || same_or_none(is, now.as_deref())
        || (is.is_some() && same_or_none(is, shown.as_deref()))
    {
        return;
    }
    match ours.get_mut(key) {
        Some(Value::Object(now)) if deep > 0 && is.is_some_and(|is| fields(is).is_some()) => {
            changes(place, was, is, base, now, deep - 1, clashes)
        }
        _ => clashes.push(place.to_string()),
    }
}

/// The nodes of a file by path, with every value in them by section and name; a field of the node itself is in [`NODE`].
type Nodes<'a> = HashMap<String, HashMap<(&'static str, String), &'a RawValue>>;

const NODE: &str = "";

/// Whether this is a field of a node next to its path and its sections.
fn is_field(key: &str) -> bool {
    key != "path" && !SECTIONS.contains(&key)
}

/// The nodes of a file. A path or name that occurs again: the last one counts.
fn by_path(file: &RawValue) -> Result<Nodes<'_>, SaveError> {
    let data = fields(file)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .find(|(key, _)| key == "data")
        .map(|(_, data)| data);
    let nodes = data
        .and_then(elements)
        .ok_or_else(|| not_ifcx("data is not a list"))?;
    let mut out = Nodes::new();
    for node in nodes.into_iter().filter_map(fields) {
        let Some(path) = node
            .iter()
            .rev()
            .find(|(key, _)| key == "path")
            .and_then(|(_, p)| serde_json::from_str::<String>(p.get()).ok())
        else {
            continue;
        };
        let into = out.entry(path).or_default();
        into.extend(
            node.iter()
                .filter(|(key, _)| is_field(key))
                .map(|(key, raw)| ((NODE, key.clone()), *raw)),
        );
        for section in SECTIONS {
            for (_, raw) in node.iter().filter(|(key, _)| key == section) {
                into.extend(
                    fields(raw)
                        .unwrap_or_default()
                        .into_iter()
                        .map(|(name, raw)| ((section, name), raw)),
                );
            }
        }
    }
    Ok(out)
}

/// The nodes of the tool, without those that others took away; what both changed goes into `clashes`.
fn changed_nodes(
    was: &RawValue,
    is: &RawValue,
    base: &[Value],
    mut ours: Vec<Value>,
    separate: &[&str],
    clashes: &mut Vec<String>,
) -> Result<Vec<Value>, SaveError> {
    let (was, is) = (by_path(was)?, by_path(is)?);
    let before: HashMap<&str, &Value> = base.iter().map(|n| (path(n), n)).collect();
    // An object that both gave a new place would be in both.
    let mut theirs: HashMap<String, Vec<(&str, &str)>> = HashMap::new();
    for (from, names) in &is {
        for ((_, name), raw) in names
            .iter()
            .filter(|((section, _), _)| *section == "children")
        {
            let old = was
                .get(from)
                .and_then(|n| n.get(&("children", name.clone())))
                .copied();
            if let Some(to) =
                text_of(raw).filter(|to| was.contains_key(to) && !same_or_none(old, Some(raw)))
            {
                theirs.entry(to).or_default().push((from, name));
            }
        }
    }
    for (from, name, to) in new_links(base, &ours) {
        if theirs
            .get(&to)
            .is_some_and(|all| !all.contains(&(&from, &name)))
        {
            clashes.push(format!("{from}/{name}"));
        }
    }
    let now: HashSet<String> = ours.iter().map(|n| path(n).to_string()).collect();
    let gone = |path: &str| was.contains_key(path) && !is.contains_key(path);
    let value = |file: &Nodes, path: &str, section: &'static str, name: &str| {
        file.get(path)
            .and_then(|n| n.get(&(section, name.to_string())))
            .map(|raw| (*raw).to_owned())
    };
    // An object that others took away: it stays away, unless the user worked on it.
    ours.retain(|node| {
        !(gone(path(node)) && equal_or_none(before.get(path(node)).copied(), Some(node)))
    });
    for node in ours.iter_mut() {
        let at = path(node).to_string();
        let base = before.get(at.as_str()).copied();
        if equal_or_none(base, Some(node)) {
            continue;
        }
        if gone(&at) {
            clashes.push(at);
            continue;
        }
        let old = base.and_then(Value::as_object).into_iter().flatten();
        let mut fields: Vec<&String> = old.map(|(name, _)| name).collect();
        let own_fields: Vec<String> = node
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, _)| name.clone())
            .collect();
        fields.extend(own_fields.iter());
        fields.retain(|name| is_field(name));
        fields.sort();
        fields.dedup();
        for name in fields {
            let Some(own) = node.as_object_mut() else {
                continue;
            };
            change(
                &format!("{at}/{name}"),
                value(&was, &at, NODE, name).as_deref(),
                value(&is, &at, NODE, name).as_deref(),
                base.and_then(|b| b.get(name)),
                name,
                own,
                0,
                clashes,
            );
        }
        for section in SECTIONS {
            let old = base.and_then(|b| b[section].as_object());
            let Some(own) = node.get_mut(section).and_then(Value::as_object_mut) else {
                // The tool left the whole section out: the same as taking away every name in it.
                clashes.extend(
                    old.into_iter()
                        .flat_map(|o| o.keys())
                        .filter(|name| {
                            !same_or_none(
                                value(&was, &at, section, name).as_deref(),
                                value(&is, &at, section, name).as_deref(),
                            ) && value(&is, &at, section, name).is_some()
                        })
                        .map(|name| format!("{at}/{name}")),
                );
                continue;
            };
            let names: Vec<String> = old
                .into_iter()
                .flat_map(|o| o.keys())
                .filter(|name| !own.contains_key(*name))
                .chain(own.keys())
                .cloned()
                .collect();
            for name in names {
                let before = old.and_then(|o| o.get(&name));
                let (was, there) = (
                    value(&was, &at, section, &name),
                    value(&is, &at, section, &name),
                );
                change(
                    &format!("{at}/{name}"),
                    was.as_deref(),
                    there.as_deref(),
                    before,
                    &name,
                    own,
                    if separate.contains(&name.as_str()) {
                        usize::MAX
                    } else {
                        0
                    },
                    clashes,
                );
                // A new link to an object that is not there any more.
                if section != "attributes"
                    && own.get(&name) != before
                    && own.get(&name).and_then(Value::as_str).is_some_and(gone)
                {
                    clashes.push(format!("{at}/{name}"));
                }
            }
        }
    }
    for (at, node) in before
        .iter()
        .filter(|(path, _)| !now.contains(**path) && is.contains_key(**path))
    {
        // Removing the node drops only values the tool knew, including fields on the node itself.
        let opened = was.get(*at);
        for (key @ (section, name), &there) in &is[*at] {
            let known = match *section {
                NODE => node.get(name),
                _ => node[*section].get(name),
            };
            let Some(shown) = known else { continue };
            if !same_or_none(opened.and_then(|n| n.get(key)).copied(), Some(there))
                && !same_or_none(raw(shown).as_deref(), Some(there))
            {
                clashes.push(format!("{at}/{name}"));
            }
        }
        // The user took it away, and others hung something under it.
        for ((section, name), raw) in is[*at]
            .iter()
            .filter(|((section, _), _)| *section == "children")
        {
            if !same_or_none(value(&was, at, section, name).as_deref(), Some(raw)) {
                clashes.push(format!("{at}/{name}"));
            }
        }
        // Or they now point at it.
        for (from, names) in &is {
            for ((section, name), raw) in names
                .iter()
                .filter(|((section, _), _)| matches!(*section, "children" | "inherits"))
            {
                let new = !same_or_none(value(&was, from, section, name).as_deref(), Some(raw));
                if new && serde_json::from_str::<String>(raw.get()).is_ok_and(|to| to == **at) {
                    clashes.push(format!("{from}/{name}"));
                }
            }
        }
    }
    clashes.sort();
    clashes.dedup();
    Ok(ours)
}

/// What an import is recognised by: the file it names.
fn uri(import: &Value) -> String {
    import["uri"]
        .as_str()
        .map_or_else(|| import.to_string(), str::to_string)
}

/// A name for every import. The same `uri` may be there more than once.
fn names(imports: &[Value]) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    imports
        .iter()
        .map(|import| {
            let uri = uri(import);
            let times = seen.entry(uri.clone()).or_default();
            *times += 1;
            if *times == 1 {
                uri
            } else {
                format!("{uri} ({times})")
            }
        })
        .collect()
}

fn list(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// The names that are in both lists, in the order of the first.
fn common(a: &[String], b: &[String]) -> Vec<String> {
    a.iter().filter(|name| b.contains(name)).cloned().collect()
}

/// The imports of the file (`there`) in the order to write them, when the tool had `base` and has `ours`.
fn ordered(base: &[Value], there: &[String], ours: &[Value]) -> Vec<String> {
    let (before, now): (&[String], &[String]) = (&names(base), &names(ours));
    // The user changed something in this import, or put it on the other side of another one.
    let touched = |name: &String| {
        let place = |list: &[String], name: &String| list.iter().position(|n| n == name);
        let (Some(was), Some(is)) = (place(before, name), place(now, name)) else {
            return true;
        };
        !equal(&base[was], &ours[is])
            || before.iter().enumerate().any(|(i, other)| {
                place(now, other).is_some_and(|other| (i < was) != (other < is) && i != was)
            })
    };
    let stays = |name: &&String| match there.contains(name) {
        true => now.contains(name) || !before.contains(name),
        // The tool showed it while the file does not have it: a default, which stays out until the user touches it.
        false => touched(name),
    };
    // The order to write: that of the file, or that of the tool when the user changed it.
    let moved = common(before, now) != common(now, before);
    let (first, second) = if moved { (now, there) } else { (there, now) };
    let mut order: Vec<String> = first.iter().filter(stays).cloned().collect();
    for (i, name) in second.iter().enumerate().filter(|(_, name)| stays(name)) {
        if order.contains(name) {
            continue;
        }
        // Next to its neighbour in the list it comes from.
        let place = |name: &String| order.iter().position(|o| o == name);
        let at = second[..i]
            .iter()
            .rev()
            .find_map(place)
            .map(|p| p + 1)
            .or_else(|| second[i + 1..].iter().find_map(place))
            .unwrap_or(order.len());
        order.insert(at, name.clone());
    }
    order
}

/// One order for the imports that two people changed: `was` for both, then `a` and `b`. `None` when they do not agree,
/// or when nothing says which of two goes first, such as when both added one at the end.
fn one_order(was: &[String], a: &[String], b: &[String]) -> Option<Vec<String>> {
    let all: Vec<&String> = a
        .iter()
        .filter(|name| b.contains(name) || !was.contains(name))
        .chain(b.iter().filter(|n| !a.contains(n) && !was.contains(n)))
        .collect();
    let places = |list: &[String]| -> Vec<Option<usize>> {
        all.iter()
            .map(|name| list.iter().position(|n| n == *name))
            .collect()
    };
    let (was, a, b) = (places(was), places(a), places(b));
    let first = |list: &[Option<usize>], x: usize, y: usize| Some(list[x]? < list[y]?);
    let count = all.len();
    let mut before = vec![vec![false; count]; count];
    for x in 0..count {
        for y in x + 1..count {
            let decided = match (first(&a, x, y), first(&b, x, y)) {
                (Some(a), Some(b)) if a != b => match first(&was, x, y)? {
                    was if was == a => Some(b),
                    _ => Some(a),
                },
                (a, b) => a.or(b),
            };
            if let Some(yes) = decided {
                (before[x][y], before[y][x]) = (yes, !yes);
            }
        }
    }
    // Through one in between.
    for k in 0..count {
        let after = before[k].clone();
        for row in before.iter_mut().filter(|row| row[k]) {
            row.iter_mut().zip(&after).for_each(|(to, k)| *to |= k);
        }
    }
    let sure =
        (0..count).all(|x| !before[x][x] && (x + 1..count).all(|y| before[x][y] != before[y][x]));
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&x| count - before[x].iter().filter(|b| **b).count());
    sure.then(|| order.into_iter().map(|x| all[x].clone()).collect())
}

/// The imports of the file with what the tool changed in them: added, taken away or put in another order. A later
/// import goes over an earlier one, so the order counts.
fn imports<'a>(
    base: &Value,
    theirs: &[&'a RawValue],
    ours: &Value,
    order: Option<Vec<String>>,
) -> Vec<Out<'a>> {
    let (base, ours) = (list(base), list(ours));
    let (before, now) = (names(&base), names(&ours));
    let there: Vec<Value> = theirs
        .iter()
        .map(|raw| serde_json::from_str(raw.get()).unwrap_or_default())
        .collect();
    let there = names(&there);
    let order = order.unwrap_or_else(|| ordered(&base, &there, &ours));
    let find = |list: &[String], name: &String| list.iter().position(|n| n == name);
    order
        .iter()
        .map(|name| match (find(&there, name), find(&now, name)) {
            (Some(file), Some(own)) => value(
                find(&before, name).map(|i| &base[i]),
                theirs[file],
                &ours[own],
            ),
            (Some(file), None) => Out::Kept(theirs[file]),
            (None, own) => Out::New(own.map(|i| ours[i].clone()).unwrap_or_default()),
        })
        .collect()
}

/// The same look at the imports as [`changes`] has at an object.
fn changed_imports(
    was: &RawValue,
    is: &RawValue,
    base: &Value,
    ours: &mut Value,
    clashes: &mut Vec<String>,
) -> Result<Option<Vec<String>>, SaveError> {
    let read = |file: &RawValue| -> Result<Vec<Value>, SaveError> {
        let Some((_, all)) = fields(file)
            .unwrap_or_default()
            .into_iter()
            .rev()
            .find(|(key, _)| key == "imports")
        else {
            return Ok(Vec::new());
        };
        serde_json::from_str(all.get()).map_err(|_| not_ifcx("imports is not a list"))
    };
    let (was, is, base, mut own) = (read(was)?, read(is)?, list(base), list(&ours["imports"]));
    let find = |list: &[Value], name: &str| {
        names(list)
            .iter()
            .position(|n| n == name)
            .map(|i| list[i].clone())
    };
    // What the others took away stays away, unless the user changed it.
    let mut own_names = names(&own).into_iter();
    own.retain(|item| {
        let name = own_names.next().unwrap_or_default();
        !(find(&was, &name).is_some()
            && find(&is, &name).is_none()
            && equal_or_none(find(&base, &name).as_ref(), Some(item)))
    });
    for name in names(&base)
        .into_iter()
        .chain(names(&own))
        .collect::<HashSet<_>>()
    {
        let (before, now, old, new) = (
            find(&base, &name),
            find(&own, &name),
            find(&was, &name),
            find(&is, &name),
        );
        let gone = old.is_some() && new.is_none();
        if !equal_or_none(before.as_ref(), now.as_ref())
            && !equal_or_none(old.as_ref(), new.as_ref())
            && !equal_or_none(new.as_ref(), now.as_ref())
            && !(gone && now.is_none())
        {
            clashes.push(format!("imports/{name}"));
        }
    }
    let old = names(&was);
    let mine = ordered(&base, &old, &list(&ours["imports"]));
    let order = one_order(&old, &mine, &names(&is));
    if !equal(&base.clone().into(), &ours["imports"]) && order.is_none() {
        clashes.push("imports".into());
    }
    if ours["imports"].is_array() {
        ours["imports"] = own.into();
    }
    Ok(order)
}

/// A value to write.
fn value<'a>(base: Option<&Value>, theirs: &'a RawValue, ours: &Value) -> Out<'a> {
    // Not changed, or what the file says already.
    if base.is_some_and(|base| equal(base, ours))
        || raw(ours).is_some_and(|ours| same(theirs, &ours))
    {
        return Out::Kept(theirs);
    }
    if let (Value::Object(ours), Some(theirs)) = (ours, fields(theirs)) {
        return Out::Object(object(base, &theirs, ours));
    }
    if let (Value::Array(ours), Some(Value::Array(base)), Some(theirs)) =
        (ours, base, elements(theirs))
    {
        let file: Vec<Value> = theirs
            .iter()
            .map(|raw| serde_json::from_str(raw.get()).unwrap_or_default())
            .collect();
        let pair = pairs(&file, base);
        let from = pair
            .as_ref()
            .and_then(|pair| origins(base, ours, |i| knows(&base[i], &file[pair[i]])));
        return match (pair, from) {
            (Some(pair), Some(from)) => Out::Array(array(base, &theirs, &pair, ours, &from)),
            // A list of plain values that the tool works out itself, such as the points of a circle.
            _ if file.iter().chain(base).all(plain) => Out::New(ours.clone().into()),
            _ => Out::Unclear(ours.clone().into()),
        };
    }
    // The same value, perhaps with more digits than the tool keeps.
    if serde_json::from_str::<Value>(theirs.get()).is_ok_and(|t| t == *ours) {
        return Out::Kept(theirs);
    }
    Out::New(ours.clone())
}

/// Whether there is no object in it, so nothing that the tool may not know.
fn plain(value: &Value) -> bool {
    match value {
        Value::Object(_) => false,
        Value::Array(all) => all.iter().all(plain),
        _ => true,
    }
}

fn object<'a>(
    base: Option<&Value>,
    theirs: &[(String, &'a RawValue)],
    ours: &Map<String, Value>,
) -> Vec<(String, Out<'a>)> {
    let before = |key: &str| base.and_then(|b| b.get(key));
    let mut out = Vec::new();
    for (key, raw) in theirs {
        match ours.get(key) {
            Some(now) => out.push((key.clone(), value(before(key), raw, now))),
            // The tool knew it and left it out: the user took it away. Never known to the tool: not ours to drop.
            None if before(key).is_some() => {}
            None => out.push((key.clone(), Out::Kept(raw))),
        }
    }
    let there: HashSet<&String> = theirs.iter().map(|(key, _)| key).collect();
    out.extend(
        ours.iter()
            .filter(|(key, now)| !there.contains(key) && !equal_or_none(before(key), Some(now)))
            .map(|(key, now)| (key.clone(), Out::New(now.clone()))),
    );
    out
}

/// Whether this can be the element of the file that the tool shows as `base`. A field that the file does not have is a
/// default of the tool, and of a list the tool may leave out what it does not know.
fn holds(theirs: &Value, base: &Value) -> bool {
    match (theirs, base) {
        (Value::Object(theirs), Value::Object(base)) => base
            .iter()
            .all(|(key, base)| theirs.get(key).is_none_or(|theirs| holds(theirs, base))),
        (Value::Array(theirs), Value::Array(base)) => in_order(theirs, base).is_some(),
        _ => equal(theirs, base),
    }
}

/// For every element of `base` the one of the file, when the tool kept the order and at most left some out.
fn in_order(theirs: &[Value], base: &[Value]) -> Option<Vec<usize>> {
    let mut next = 0;
    base.iter()
        .map(|base| {
            let found = next
                + theirs
                    .get(next..)?
                    .iter()
                    .position(|theirs| holds(theirs, base))?;
            next = found + 1;
            Some(found)
        })
        .collect()
}

/// For every element of `base` the one of the file: with the same `id`, in the same place, or in the same order.
/// `None` when that cannot be seen.
fn pairs(theirs: &[Value], base: &[Value]) -> Option<Vec<usize>> {
    let ids = by_id(theirs);
    let with_id: Option<Vec<usize>> = base
        .iter()
        .map(|item| ids.get(&id(item)?).copied())
        .collect();
    if let Some(all) = with_id.filter(|all| all.iter().collect::<HashSet<_>>().len() == all.len()) {
        return Some(all);
    }
    // In the same place, also when the tool shows an element a little differently, such as rounded. Unless that
    // element is somewhere else in the file: then the tool put the list in another order.
    if theirs.len() == base.len() {
        let there: HashSet<String> = match theirs.iter().all(plain) {
            true => theirs.iter().map(Value::to_string).collect(),
            false => HashSet::new(),
        };
        let elsewhere = |item: &Value| {
            there.contains(&item.to_string())
                || there.is_empty() && theirs.iter().any(|t| holds(t, item))
        };
        if !theirs
            .iter()
            .zip(base)
            .any(|(theirs, base)| !holds(theirs, base) && elsewhere(base))
        {
            return Some((0..base.len()).collect());
        }
    }
    in_order(theirs, base)
}

/// The `id` of an element, when it has one.
fn id(item: &Value) -> Option<String> {
    item.get("id")
        .filter(|id| !id.is_null())
        .map(Value::to_string)
}

/// Where every `id` is that occurs once.
fn by_id(items: &[Value]) -> HashMap<String, usize> {
    let mut found: HashMap<String, Option<usize>> = HashMap::new();
    for (i, id) in items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| Some((i, id(item)?)))
    {
        found
            .entry(id)
            .and_modify(|place| *place = None)
            .or_insert(Some(i));
    }
    found
        .into_iter()
        .filter_map(|(id, i)| Some((id, i?)))
        .collect()
}

/// Whether the tool shows everything that is in this part of the file, so nothing gets lost with it.
fn knows(base: &Value, theirs: &Value) -> bool {
    match (theirs, base) {
        (Value::Object(theirs), Value::Object(base)) => theirs
            .iter()
            .all(|(key, theirs)| base.get(key).is_some_and(|base| knows(base, theirs))),
        (Value::Array(theirs), Value::Array(base)) => {
            theirs.len() == base.len()
                && theirs
                    .iter()
                    .zip(base)
                    .all(|(theirs, base)| knows(base, theirs))
        }
        (Value::Object(_) | Value::Array(_), _) => false,
        _ => true,
    }
}

/// The largest table for [`unchanged`].
const TABLE: usize = 4_000_000;

/// Pairs of places in `a` and `b` with the same text, both in ascending order and as many as possible.
fn unchanged(a: &[String], b: &[String]) -> Vec<(usize, usize)> {
    let first = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let (a_left, b_left) = (&a[first..], &b[first..]);
    let last = a_left
        .iter()
        .rev()
        .zip(b_left.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (a_mid, b_mid) = (
        &a_left[..a_left.len() - last],
        &b_left[..b_left.len() - last],
    );
    let mut found: Vec<(usize, usize)> = (0..first).map(|i| (i, i)).collect();
    if a_mid.len().saturating_mul(b_mid.len()) <= TABLE {
        // The longest common subsequence.
        let width = b_mid.len() + 1;
        let mut most = vec![0u32; (a_mid.len() + 1) * width];
        for i in (0..a_mid.len()).rev() {
            for j in (0..b_mid.len()).rev() {
                most[i * width + j] = if a_mid[i] == b_mid[j] {
                    most[(i + 1) * width + j + 1] + 1
                } else {
                    most[(i + 1) * width + j].max(most[i * width + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < a_mid.len() && j < b_mid.len() {
            if a_mid[i] == b_mid[j] {
                found.push((first + i, first + j));
                (i, j) = (i + 1, j + 1);
            } else if most[(i + 1) * width + j] >= most[i * width + j + 1] {
                i += 1;
            } else {
                j += 1;
            }
        }
    } else {
        // Too long for that: every element with the next one that is the same.
        let mut places: HashMap<&String, Vec<usize>> = HashMap::new();
        for (i, item) in a_mid.iter().enumerate() {
            places.entry(item).or_default().push(i);
        }
        let mut next = 0;
        for (j, item) in b_mid.iter().enumerate() {
            let Some(places) = places.get(item) else {
                continue;
            };
            if let Some(&i) = places.get(places.partition_point(|&i| i < next)) {
                found.push((first + i, first + j));
                next = i + 1;
            }
        }
    }
    found.extend((0..last).map(|k| (a.len() - last + k, b.len() - last + k)));
    found
}

/// For every element of `ours` the one of `base` it was, and whether it changed. Only an `id` says that for sure.
/// Without one, elements that did not change are found first, also when they moved. What is left between two of those
/// is the same element when there are as many as there were. Otherwise it cannot be seen: `None` when an element with
/// something in it that the tool does not show (`!known`) could get lost with it.
fn origins(
    base: &[Value],
    ours: &[Value],
    known: impl Fn(usize) -> bool,
) -> Option<Vec<Option<usize>>> {
    let mut from: Vec<Option<usize>> = vec![None; ours.len()];
    let (before, now) = (by_id(base), by_id(ours));
    let without = |items: &[Value],
                   one: &HashMap<String, usize>,
                   other: &HashMap<String, usize>|
     -> Vec<usize> {
        (0..items.len())
            .filter(|&i| {
                id(&items[i]).is_none_or(|id| !(one.contains_key(&id) && other.contains_key(&id)))
            })
            .collect()
    };
    for (id, &j) in &now {
        from[j] = before.get(id).copied();
    }
    let (b, o) = (without(base, &before, &now), without(ours, &now, &before));
    let text = |items: &[Value], places: &[usize]| {
        places
            .iter()
            .map(|&i| items[i].to_string())
            .collect::<Vec<_>>()
    };
    let (b_text, o_text) = (text(base, &b), text(ours, &o));
    let fixed = unchanged(&b_text, &o_text);
    let mut used = vec![false; b.len()];
    for &(i, j) in &fixed {
        (used[i], from[o[j]]) = (true, Some(b[i]));
    }
    // The same element in another place.
    let mut left: HashMap<&String, Vec<usize>> = HashMap::new();
    for i in (0..b.len()).rev().filter(|&i| !used[i]) {
        left.entry(&b_text[i]).or_default().push(i);
    }
    let mut moved = false;
    for (j, text) in o_text.iter().enumerate() {
        if from[o[j]].is_none() {
            if let Some(i) = left.get_mut(text).and_then(Vec::pop) {
                (used[i], from[o[j]], moved) = (true, Some(b[i]), true);
            }
        }
    }
    // What changed: between two that stayed, or anywhere when elements moved.
    let mut ends = if moved { Vec::new() } else { fixed };
    ends.push((b.len(), o.len()));
    let (mut i, mut j) = (0, 0);
    for (i_end, j_end) in ends {
        let was: Vec<usize> = (i..i_end).filter(|&i| !used[i]).map(|i| b[i]).collect();
        let is: Vec<usize> = (j..j_end)
            .map(|j| o[j])
            .filter(|&j| from[j].is_none())
            .collect();
        // One with an `id` that only one side has is taken away or new.
        let was: Vec<usize> = was
            .into_iter()
            .filter(|&i| id(&base[i]).is_none())
            .collect();
        let is: Vec<usize> = is.into_iter().filter(|&j| id(&ours[j]).is_none()).collect();
        if was.len() == is.len() {
            for (was, is) in was.into_iter().zip(is) {
                if base[was].get("type") == ours[is].get("type") {
                    from[is] = Some(was);
                }
            }
        } else if !is.is_empty() && !was.iter().all(|&i| known(i)) {
            return None;
        }
        (i, j) = (i_end + 1, j_end + 1);
    }
    Some(from)
}

/// A list of the tool itself. An element it did not change keeps its text, also when it moved; one that did change keeps
/// the fields the tool does not know. What the tool did not show stays behind the one it stood behind.
///
/// `pair` has the element of the file for every one of `base`, and `from` the one of `base` for every one of `ours`.
fn array<'a>(
    base: &[Value],
    theirs: &[&'a RawValue],
    pair: &[usize],
    ours: &[Value],
    from: &[Option<usize>],
) -> Vec<Out<'a>> {
    let shown: HashMap<usize, usize> = pair.iter().enumerate().map(|(i, &k)| (k, i)).collect();
    let used: HashSet<usize> = from.iter().flatten().copied().collect();
    let mut hidden: HashMap<Option<usize>, Vec<Out>> = HashMap::new();
    let mut behind = None;
    for (k, raw) in theirs.iter().enumerate() {
        match shown.get(&k) {
            Some(i) if used.contains(i) => behind = Some(*i),
            Some(_) => {}
            None => hidden.entry(behind).or_default().push(Out::Kept(raw)),
        }
    }
    let mut out = hidden.remove(&None).unwrap_or_default();
    for (j, now) in ours.iter().enumerate() {
        out.push(match from[j] {
            Some(i) => value(Some(&base[i]), theirs[pair[i]], now),
            None => Out::New(now.clone()),
        });
        out.extend(
            from[j]
                .and_then(|i| hidden.remove(&Some(i)))
                .unwrap_or_default(),
        );
    }
    out
}

fn path(node: &Value) -> &str {
    node["path"].as_str().unwrap_or("")
}

/// The nodes of the file. A path may occur more than once (IFCX puts those together, the last one counts), so all nodes
/// of one path are handled as one.
fn nodes<'a>(base: &[Value], theirs: &[&'a RawValue], ours: &[Value]) -> Vec<Out<'a>> {
    let before: HashMap<&str, &Value> = base.iter().map(|n| (path(n), n)).collect();
    let now: HashMap<&str, &Value> = ours.iter().map(|n| (path(n), n)).collect();
    let paths: Vec<Option<String>> = theirs
        .iter()
        .map(|raw| {
            fields(raw)?
                .into_iter()
                .rev()
                .find(|(key, _)| key == "path")
                .and_then(|(_, p)| serde_json::from_str(p.get()).ok())
        })
        .collect();
    let mut groups: HashMap<&str, Vec<&'a RawValue>> = HashMap::new();
    for (path, raw) in paths.iter().zip(theirs) {
        if let Some(path) = path {
            groups.entry(path).or_default().push(raw);
        }
    }
    let merged = |path: &str| {
        node(
            before.get(path).copied(),
            &groups[path],
            now.get(path).copied(),
        )
    };
    // Nodes of the tool keep the order the tool gives them, in the places its nodes had; the others stay where they are.
    let mut next = ours.iter();
    let write = |n: &Value| match groups.contains_key(path(n)) {
        true => merged(path(n)),
        false => added(before.get(path(n)).copied(), n)
            .map(Out::New)
            .into_iter()
            .collect(),
    };
    let mut out = Vec::new();
    // The other nodes of a path that was already written, each for its own place.
    let mut rest: HashMap<&str, std::vec::IntoIter<Out>> = HashMap::new();
    for (place, raw) in paths.iter().zip(theirs) {
        let Some(place) = place
            .as_deref()
            .filter(|p| before.contains_key(p) || now.contains_key(p))
        else {
            out.push(Out::Kept(raw));
            continue;
        };
        if let Some(rest) = rest.get_mut(place) {
            out.extend(rest.next());
            continue;
        }
        let mut written = match now.contains_key(place) {
            false => merged(place),
            true => match next.next() {
                Some(n) if path(n) == place => merged(place),
                // Another node of the tool comes here now: all of its path at once.
                other => {
                    out.extend(other.map(write).unwrap_or_default());
                    Vec::new()
                }
            },
        }
        .into_iter();
        out.extend(written.next());
        rest.insert(place, written);
    }
    for n in next {
        out.extend(write(n));
    }
    out
}

/// What to write of a node that the file does not have: without the defaults that the tool showed there already.
fn added(base: Option<&Value>, ours: &Value) -> Option<Value> {
    let Some(base) = base else {
        return Some(ours.clone());
    };
    if equal(base, ours) {
        return None;
    }
    let mut node = ours.clone();
    for section in SECTIONS {
        if let Some(own) = node.get_mut(section).and_then(Value::as_object_mut) {
            own.retain(|name, now| !equal_or_none(base[section].get(&*name), Some(now)));
        }
    }
    if let Some(node) = node.as_object_mut() {
        node.retain(|key, now| !is_field(key) || !equal_or_none(base.get(&*key), Some(now)));
    }
    Some(node)
}

/// All nodes of one path. Without `ours` the user took the object away: what other software wrote on it stays, and
/// without that the node goes.
fn node<'a>(base: Option<&Value>, theirs: &[&'a RawValue], ours: Option<&Value>) -> Vec<Out<'a>> {
    if ours.is_some() && equal_or_none(base, ours) {
        return theirs.iter().map(|raw| Out::Kept(raw)).collect();
    }
    let section = |node: Option<&Value>, name: &str| {
        node.and_then(|n| n[name].as_object())
            .cloned()
            .unwrap_or_default()
    };
    let all: Vec<Vec<(String, &RawValue)>> = theirs
        .iter()
        .map(|raw| fields(raw).unwrap_or_default())
        .collect();
    // The names in every section of every node.
    type Names = Vec<(String, HashSet<String>)>;
    let names: Vec<Names> = all
        .iter()
        .map(|entry| {
            entry
                .iter()
                .filter_map(|(key, raw)| {
                    Some((
                        key.clone(),
                        fields(raw)?.into_iter().map(|(name, _)| name).collect(),
                    ))
                })
                .collect()
        })
        .collect();
    let has = |names: &Names, key: &str, name: &str| {
        names.iter().any(|(k, all)| k == key && all.contains(name))
    };
    let mut out: Vec<Vec<(String, Out)>> = all.iter().map(|_| Vec::new()).collect();
    let mut left = vec![false; all.len()];
    for (i, entry) in all.iter().enumerate() {
        for (key, raw) in entry {
            let Some(theirs) = SECTIONS
                .contains(&key.as_str())
                .then(|| fields(raw))
                .flatten()
            else {
                // A field of the node itself, next to its path and its sections.
                let field = is_field(key);
                let last = !all[i + 1..].iter().flatten().any(|(name, _)| name == key);
                let known = |node: Option<&Value>| node.and_then(|n| n.get(key)).cloned();
                match known(ours) {
                    Some(now) if field && last => {
                        out[i].push((key.clone(), value(known(base).as_ref(), raw, &now)))
                    }
                    None if field && known(base).is_some() => continue,
                    _ => out[i].push((key.clone(), Out::Kept(raw))),
                }
                left[i] |= field;
                continue;
            };
            let (before, now) = (section(base, key), section(ours, key));
            // Only the last of several nodes with this key counts, so a change goes there.
            let last = |name: &str| !names[i + 1..].iter().any(|names| has(names, key, name));
            let mut kept = Vec::new();
            for (name, raw) in &theirs {
                match now.get(name) {
                    Some(now) if last(name) => {
                        kept.push((name.clone(), value(before.get(name), raw, now)))
                    }
                    None if before.contains_key(name) => {}
                    _ => kept.push((name.clone(), Out::Kept(raw))),
                }
            }
            left[i] |= !kept.is_empty();
            out[i].push((key.clone(), Out::Object(kept)));
        }
    }
    if ours.is_none() {
        return out
            .into_iter()
            .zip(left)
            .filter(|(_, left)| *left)
            .map(|(node, _)| Out::Object(node))
            .collect();
    }
    for (key, now) in ours.and_then(Value::as_object).into_iter().flatten() {
        let there = !is_field(key) || all.iter().flatten().any(|(name, _)| name == key);
        if !there && !equal_or_none(base.and_then(|b| b.get(key)), Some(now)) {
            out[0].push((key.clone(), Out::New(now.clone())));
        }
    }
    for key in SECTIONS {
        let now = section(ours, key);
        let new: Vec<(String, Out)> = now
            .iter()
            .filter(|(name, v)| {
                !names.iter().any(|names| has(names, key, name))
                    && !equal_or_none(base.and_then(|b| b[key].get(name)), Some(v))
            })
            .map(|(name, v)| (name.clone(), Out::New(v.clone())))
            .collect();
        if new.is_empty() {
            continue;
        }
        match out[0].iter_mut().find(|(k, _)| k == key) {
            Some((_, Out::Object(into))) => into.extend(new),
            Some((_, other)) => *other = Out::Object(new),
            None => out[0].push((key.to_string(), Out::Object(new))),
        }
    }
    out.into_iter().map(Out::Object).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Case<'a> {
        name: String,
        #[serde(borrow)]
        opened: &'a RawValue,
        #[serde(borrow)]
        current: &'a RawValue,
        base: Value,
        ours: Value,
        #[serde(borrow, default)]
        result: Option<&'a RawValue>,
        #[serde(default)]
        separate: Vec<&'a str>,
        #[serde(default)]
        clash: Vec<String>,
    }

    #[derive(serde::Deserialize)]
    struct Cases<'a> {
        #[serde(borrow)]
        cases: Vec<Case<'a>>,
    }

    #[test]
    fn what_someone_else_saved_in_the_meantime_stays() {
        let cases: Cases =
            serde_json::from_str(include_str!("../../../conformance/save-and-merge.json")).unwrap();
        for case in cases.cases {
            let saved = save_onto(
                case.current.get(),
                case.opened.get(),
                &case.base,
                &case.ours,
                &case.separate,
            );
            match case.result {
                Some(result) => {
                    let saved = saved.unwrap_or_else(|e| panic!("{}: {e}", case.name));
                    assert!(
                        same(serde_json::from_str(&saved).unwrap(), result),
                        "{}: {saved}",
                        case.name
                    );
                }
                None => {
                    assert_eq!(saved, Err(SaveError::Clash(case.clash)), "{}", case.name);
                }
            }
        }
    }

    #[test]
    fn data_of_other_software_stays_at_every_level() {
        let text = include_str!("../../../conformance/unknown-data.ifcx");
        let tool = |price: f64| serde_json::json!({ "data": [{ "path": "lijn-7", "attributes": { "acme::cost": { "price": price } } }] });
        assert_eq!(save(text, &tool(12.5), &tool(12.5)).unwrap(), text);
        let saved = save(text, &tool(12.5), &tool(13.5)).unwrap();
        let json = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        assert_eq!(json(&saved), json(&text.replace("12.5", "13.5")));
        for digits in [
            "9007199254740993123",
            "0.1234567890123456789012345",
            "1.50",
            "2.0",
        ] {
            assert!(saved.contains(digits), "{digits}");
        }
    }

    #[test]
    fn a_later_change_does_not_write_over_what_the_tool_never_saw() {
        let file = |x: i32, y: i32| serde_json::json!({ "data": [{ "path": "a", "attributes": { "x": x, "y": y } }] });
        let (opened, theirs) = (file(1, 1).to_string(), file(1, 2).to_string());
        let saved = save_onto(&theirs, &opened, &file(1, 1), &file(5, 1), &[]).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&saved).unwrap(), file(5, 2));
        // What the tool knows of the file now: its own change, not that of the other.
        let known = save(&opened, &file(1, 1), &file(5, 1)).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(
                &save_onto(&saved, &known, &file(5, 1), &file(6, 1), &[]).unwrap()
            )
            .unwrap(),
            file(6, 2)
        );
        assert!(save_onto(&saved, &known, &file(5, 1), &file(5, 9), &[])
            .unwrap_err()
            .to_string()
            .contains("a/y"));
    }

    fn file(text: &str) -> Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn imports_change_as_the_user_changed_them() {
        let text =
            r#"{"imports":[{"uri":"a","integrity":"x"},{"uri":"b"},{"uri":"acme"}],"data":[]}"#;
        let own = |uris: &[&str]| serde_json::json!({ "imports": uris.iter().map(|u| serde_json::json!({ "uri": u })).collect::<Vec<_>>(), "data": [] });
        let saved = |ours: &[&str]| {
            file(&save(text, &own(&["a", "b"]), &own(ours)).unwrap())["imports"].clone()
        };
        assert_eq!(
            saved(&["b"]),
            serde_json::json!([{ "uri": "b" }, { "uri": "acme" }])
        );
        assert_eq!(
            saved(&["b", "a"]),
            serde_json::json!([{ "uri": "b" }, { "uri": "acme" }, { "uri": "a", "integrity": "x" }])
        );
        assert_eq!(
            saved(&["n", "a", "b"]),
            serde_json::json!([{ "uri": "n" }, { "uri": "a", "integrity": "x" }, { "uri": "b" }, { "uri": "acme" }])
        );
        // The same one twice, each with something of its own.
        let twice = save(
            r#"{"imports":[{"uri":"a","p":1},{"uri":"a","p":2}],"data":[]}"#,
            &own(&[]),
            &own(&["n"]),
        )
        .unwrap();
        assert_eq!(
            file(&twice)["imports"],
            serde_json::json!([{ "uri": "a", "p": 1 }, { "uri": "a", "p": 2 }, { "uri": "n" }])
        );
        // The others took all of them away: only what the user added comes back.
        let theirs = save_onto(
            r#"{"data":[]}"#,
            text,
            &own(&["a", "b"]),
            &own(&["a", "b", "n"]),
            &[],
        )
        .unwrap();
        assert_eq!(
            file(&theirs)["imports"],
            serde_json::json!([{ "uri": "n" }])
        );
    }

    #[test]
    fn two_people_get_one_order_of_imports_or_a_clash() {
        let own = |uris: &str| serde_json::json!({ "imports": uris.chars().map(|u| serde_json::json!({ "uri": u.to_string() })).collect::<Vec<_>>(), "data": [] });
        let merged = |was: &str, mine: &str, theirs: &str| {
            let text = |uris: &str| own(uris).to_string();
            save_onto(&text(theirs), &text(was), &own(was), &own(mine), &[]).map(|saved| {
                file(&saved)["imports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|i| i["uri"].as_str().unwrap().to_string())
                    .collect::<String>()
            })
        };
        for (was, one, other, result) in [
            ("d", "xd", "dy", Some("xdy")),
            ("de", "dxe", "dey", Some("dxey")),
            ("d", "dx", "dx", Some("dx")),
            ("abc", "cab", "abc", Some("cab")),
            ("abc", "bac", "abcx", Some("bacx")),
            ("abc", "ab", "xabc", Some("xab")),
            // Both at the end, or in one gap: which goes first?
            ("d", "dx", "dy", None),
            ("de", "dxe", "dye", None),
            ("", "x", "y", None),
            // One put a after b, the other put x between them.
            ("ab", "ba", "axb", None),
            ("abc", "bac", "acb", None),
        ] {
            for (mine, theirs) in [(one, other), (other, one)] {
                let expected = result
                    .map(str::to_string)
                    .ok_or(SaveError::Clash(vec!["imports".into()]));
                assert_eq!(
                    merged(was, mine, theirs),
                    expected,
                    "{was}: {mine} and {theirs}"
                );
            }
        }
    }

    #[test]
    fn a_default_of_the_tool_stays_out_of_the_file() {
        let text = r#"{"data":[{"path":"k1","attributes":{"label":"K1","size":{"depth":3}}}]}"#;
        let own = |label: &str, depth: i32| {
            serde_json::json!({ "header": { "author": "" }, "imports": [{ "uri": "std" }], "schemas": { "width": {}, "label": {} }, "data": [
            { "path": "k1", "children": { "part": "k2" }, "attributes": { "label": label, "width": 400, "size": { "depth": depth, "height": 300 } } },
            { "path": "k2", "attributes": { "label": label, "width": 400 } },
            { "path": "k3", "attributes": { "width": 400 } },
        ] })
        };
        let expected = |label: &str, depth: i32| {
            serde_json::json!({ "schemas": { "label": {} }, "data": [
            { "path": "k1", "attributes": { "label": label, "size": { "depth": depth } } },
            { "path": "k2", "attributes": { "label": label } },
        ] })
        };
        let saved = save(text, &own("K1", 3), &own("K9", 3)).unwrap();
        assert_eq!(file(&saved), expected("K9", 3));
        // Also when someone else changed something in the meantime.
        let theirs = text.replace("depth\":3", "depth\":4");
        let merged = save_onto(&theirs, text, &own("K1", 3), &own("K9", 3), &[]).unwrap();
        assert_eq!(file(&merged), expected("K9", 4));
        // A value that is in the file stays, also when it is the default.
        let authored = text.replace("\"label\"", "\"width\":400,\"label\"");
        let saved = file(&save(&authored, &own("K1", 3), &own("K9", 3)).unwrap());
        assert_eq!(saved["data"][0]["attributes"]["width"], 400);
        // The user made it something else: now it is theirs.
        let mut wide = own("K1", 3);
        wide["data"][0]["attributes"]["width"] = 500.into();
        let saved = file(&save(text, &own("K1", 3), &wide).unwrap());
        assert_eq!(saved["data"][0]["attributes"]["width"], 500);
    }

    #[test]
    fn a_field_of_a_node_itself_is_saved_and_merged() {
        let own = |note: Value| serde_json::json!({ "data": [{ "path": "a", "note": note, "attributes": { "x": 1 } }] });
        let text = r#"{"data":[{"path":"a","note":"n","other":1.50,"attributes":{"x":1}}]}"#;
        let saved = save(text, &own("n".into()), &own("m".into())).unwrap();
        assert!(saved.contains("1.50") && file(&saved)["data"][0]["note"] == "m");
        let theirs = text.replace("\"n\"", "\"t\"");
        let clash = save_onto(&theirs, text, &own("n".into()), &own("m".into()), &[]);
        assert_eq!(clash, Err(SaveError::Clash(vec!["a/note".into()])));
        // Not in the file yet: only once the user changes it.
        let without = r#"{"data":[{"path":"a","attributes":{"x":1}}]}"#;
        let saved = save(without, &own("n".into()), &own("m".into())).unwrap();
        assert_eq!(file(&saved), own("m".into()));
        let mut changed = own("n".into());
        changed["data"][0]["attributes"]["x"] = 2.into();
        let saved = save(without, &own("n".into()), &changed).unwrap();
        assert_eq!(file(&saved)["data"][0].get("note"), None);
    }

    #[test]
    fn a_default_import_is_written_once_the_user_touches_it() {
        let own = |imports: Value| serde_json::json!({ "imports": imports, "data": [] });
        let saved = |theirs: Value, base: Value, ours: Value| {
            let text = own(theirs).to_string();
            let saved = save(&text, &own(base.clone()), &own(ours.clone())).unwrap();
            assert_eq!(saved, save_copy(&text, &own(base), &own(ours)).unwrap());
            file(&saved)["imports"].clone()
        };
        let i = |uri: &str| serde_json::json!({ "uri": uri });
        let v2 = serde_json::json!({ "uri": "d", "integrity": "v2" });
        assert_eq!(
            saved(Value::Array(vec![]), [i("d")].into(), [v2.clone()].into()),
            Value::from([v2])
        );
        // Something else changed: the default stays out.
        assert_eq!(
            saved(
                Value::Array(vec![]),
                [i("d")].into(),
                [i("d"), i("n")].into()
            ),
            Value::from([i("n")])
        );
        // Put behind another one: that says which one counts.
        assert_eq!(
            saved(
                [i("a")].into(),
                [i("d"), i("a")].into(),
                [i("a"), i("d")].into()
            ),
            Value::from([i("a"), i("d")])
        );
        assert_eq!(
            saved(
                [i("a"), i("b")].into(),
                [i("d"), i("a"), i("b")].into(),
                [i("d"), i("b"), i("a")].into()
            ),
            Value::from([i("b"), i("a")])
        );
    }

    #[test]
    fn a_list_the_tool_sorted_or_shortened_keeps_every_element() {
        let list =
            |items: &str| format!(r#"{{"data":[{{"path":"w","attributes":{{"l":{items}}}}}]}}"#);
        let saved = |theirs: &str, base: &str, ours: &str| {
            save(&list(theirs), &file(&list(base)), &file(&list(ours)))
                .map(|s| file(&s)["data"][0]["attributes"]["l"].clone())
        };
        let sorted = saved(
            r#"[{"id":"b","n":"B","z":1},{"id":"a","n":"A","z":2}]"#,
            r#"[{"id":"a","n":"A"},{"id":"b","n":"B"}]"#,
            r#"[{"id":"a","n":"A"},{"id":"b","n":"BB"}]"#,
        );
        assert_eq!(
            sorted.unwrap(),
            file(r#"[{"id":"a","n":"A","z":2},{"id":"b","n":"BB","z":1}]"#)
        );
        let shortened = saved(
            r#"[{"id":1,"n":"A"},{"id":2,"new":1.5},{"id":3,"n":"C","z":3}]"#,
            r#"[{"id":1,"n":"A"},{"id":3,"n":"C"}]"#,
            r#"[{"id":1,"n":"A"},{"id":3,"n":"CC"}]"#,
        );
        assert_eq!(
            shortened.unwrap(),
            file(r#"[{"id":1,"n":"A"},{"id":2,"new":1.5},{"id":3,"n":"CC","z":3}]"#)
        );
        assert_eq!(
            saved(r#"["a","?","b"]"#, r#"["a","b"]"#, r#"["b"]"#).unwrap(),
            file(r#"["?","b"]"#)
        );
        assert_eq!(
            saved(r#"["b","a"]"#, r#"["a","b"]"#, r#"["a","c"]"#).unwrap(),
            file(r#"["a","c"]"#)
        );
        // Which one is which cannot be seen: rather an error than a guess.
        assert!(saved(
            r#"[{"n":"B","z":1},{"n":"A"}]"#,
            r#"[{"n":"A"},{"n":"B"}]"#,
            r#"[{"n":"A"},{"n":"C"}]"#
        )
        .unwrap_err()
        .to_string()
        .contains("w/l"));
    }

    #[test]
    fn what_the_tool_does_not_show_stays_with_its_own_element() {
        // Every letter is an element without an id; `z` is what the tool does not show.
        let own = |all: &str| {
            all.chars()
                .map(|c| serde_json::json!({ "n": c.to_string() }))
                .collect::<Vec<_>>()
        };
        let theirs = |all: &str| {
            all.chars()
                .enumerate()
                .map(|(i, c)| serde_json::json!({ "n": c.to_string(), "z": i }))
                .collect::<Vec<_>>()
        };
        let in_file = |list: Vec<Value>| serde_json::json!({ "data": [{ "path": "w", "attributes": { "l": list } }] });
        let read = |text: String| {
            file(&text)["data"][0]["attributes"]["l"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| format!("{}{}", e["n"].as_str().unwrap(), e["z"]))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let now = |was: &str, is: &str| {
            save(
                &in_file(theirs(was)).to_string(),
                &in_file(own(was)),
                &in_file(own(is)),
            )
            .map(read)
        };
        for (was, is, result) in [
            ("ABBC", "BBC", "B1 B2 C3"),
            ("xyx", "yx", "y1 x2"),
            ("AAB", "NAAB", "Nnull A0 A1 B2"),
            ("ABC", "CBA", "C2 B1 A0"),
            ("ABC", "CbA", "C2 b1 A0"),
            ("ABC", "AbC", "A0 b1 C2"),
            ("ABC", "abc", "a0 b1 c2"),
            ("ABC", "", ""),
        ] {
            assert_eq!(now(was, is).as_deref(), Ok(result), "{was} {is}");
        }
        // One taken away and the one next to it changed: which is which? Next to the file it can always be saved.
        for (was, is) in [("ABC", "bC"), ("AB", "NaB")] {
            assert_eq!(
                now(was, is),
                Err(SaveError::Unclear("w/l".into())),
                "{was} {is}"
            );
            let copy = save_copy(
                &in_file(theirs(was)).to_string(),
                &in_file(own(was)),
                &in_file(own(is)),
            )
            .unwrap();
            assert_eq!(file(&copy), in_file(own(is)));
            // Without anything the tool does not show there is nothing to lose.
            assert_eq!(
                file(
                    &save(
                        &in_file(own(was)).to_string(),
                        &in_file(own(was)),
                        &in_file(own(is))
                    )
                    .unwrap()
                ),
                in_file(own(is))
            );
        }
    }

    #[test]
    fn a_tool_may_show_an_element_a_little_differently() {
        let list =
            |items: &str| format!(r#"{{"data":[{{"path":"w","attributes":{{"l":{items}}}}}]}}"#);
        for (theirs, base, ours, result) in [
            (
                r#"[{"n":"A","c":null},{"n":"B"}]"#,
                r#"[{"n":"A","c":"-"},{"n":"B","c":"-"}]"#,
                r#"[{"n":"A","c":"-"},{"n":"X","c":"-"}]"#,
                r#"[{"n":"A","c":null},{"n":"X"}]"#,
            ),
            (
                r#"[{"x":1.23456},{"x":2}]"#,
                r#"[{"x":1.23},{"x":2}]"#,
                r#"[{"x":1.23},{"x":3}]"#,
                r#"[{"x":1.23456},{"x":3}]"#,
            ),
            (
                r#"[{"id":null,"t":"A"},{"id":null,"t":"B"}]"#,
                r#"[{"id":1,"t":"A"},{"id":2,"t":"B"}]"#,
                r#"[{"id":1,"t":"A"},{"id":2,"t":"X"}]"#,
                r#"[{"id":null,"t":"A"},{"id":null,"t":"X"}]"#,
            ),
        ] {
            assert_eq!(
                file(&save(&list(theirs), &file(&list(base)), &file(&list(ours))).unwrap()),
                file(&list(result))
            );
        }
    }

    #[test]
    fn a_tool_may_write_one_path_in_two_nodes() {
        let two = |class: &str| {
            file(&format!(
                r#"{{"data":[{{"path":"w","attributes":{{"class":"{class}"}}}},{{"path":"w","attributes":{{"geom":1}}}}]}}"#
            ))
        };
        let saved = save(&two("wall").to_string(), &two("wall"), &two("beam")).unwrap();
        assert_eq!(file(&saved), two("beam"));
        assert!(save_onto(
            &two("roof").to_string(),
            &two("wall").to_string(),
            &two("wall"),
            &two("beam"),
            &[]
        )
        .unwrap_err()
        .to_string()
        .contains("w/class"));
    }

    #[test]
    fn an_attribute_that_is_written_brings_its_schema() {
        let own = |notes: &str| serde_json::json!({ "schemas": { "o::n": { "value": 1 }, "o::unused": {} }, "data": [{ "path": "d", "attributes": { "o::n": notes } }] });
        let saved = file(
            &save(
                r#"{"schemas":{"acme::a":{}},"data":[]}"#,
                &own(""),
                &own("x"),
            )
            .unwrap(),
        );
        assert_eq!(
            saved["schemas"],
            serde_json::json!({ "acme::a": {}, "o::n": { "value": 1 } })
        );
    }

    #[test]
    fn a_node_with_many_children_is_saved_quickly() {
        let own = |n: usize| {
            let mut data = vec![
                serde_json::json!({ "path": "root", "children": (0..n).map(|i| (format!("c{i}"), Value::from(format!("p{i}")))).collect::<Map<_, _>>() }),
            ];
            data.extend(
                (0..n).map(
                    |i| serde_json::json!({ "path": format!("p{i}"), "attributes": { "x": i } }),
                ),
            );
            serde_json::json!({ "data": data })
        };
        let start = std::time::Instant::now();
        assert_eq!(
            file(&save(&own(20_000).to_string(), &own(20_000), &own(20_001)).unwrap()),
            own(20_001)
        );
        assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
    }

    #[test]
    fn a_long_list_is_saved_quickly() {
        let own = |last: f64| serde_json::json!({ "data": [{ "path": "w", "attributes": { "points": (0..10_000).map(|i| serde_json::json!([i, 0.5, if i % 2 == 0 { last } else { 0.0 }])).collect::<Vec<_>>() } }] });
        let start = std::time::Instant::now();
        let saved = save(&own(1.0).to_string(), &own(1.0), &own(2.0)).unwrap();
        assert_eq!(file(&saved), own(2.0));
        assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
    }
}
