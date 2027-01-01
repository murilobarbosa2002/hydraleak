use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::iter;
use std::ops::Bound;

use crate::extraction::{LeftOut, Payload};
use crate::framework::Framework;
use crate::har::Response;
use crate::inertia;
use crate::nuxt;
use crate::response::ResponseExamination;
use crate::rules::Rules;

const MOST_NAMES_WAITED_FROM_ONE_PLACE: usize = 100;
const MOST_BYTES_KEPT: usize = 16 * 1024 * 1024;
const BYTES_AROUND_A_NAME: usize = 256;
const BYTES_AROUND_A_PAGE: usize = 1024;
const SIGNS_THE_BROWSER_ENCODES: &[u8] = b" \"'<>`{}";

#[derive(Default)]
pub struct LaterData {
    wanted: HashMap<WhoBringsIt, HashMap<String, Vec<Waiting>>>,
    missing: HashMap<Waiting, BTreeMap<String, usize>>,
    bytes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Waiting {
    position: usize,
    framework: Framework,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FoundIn {
    APage,
    AnAnswer,
}

#[derive(PartialEq, Eq, Hash)]
enum WhoBringsIt {
    PageOfInertia {
        site: String,
        component: String,
        route: String,
    },
    FileOfNuxt {
        address: String,
    },
}

impl WhoBringsIt {
    fn bytes(&self) -> usize {
        match self {
            Self::PageOfInertia {
                site,
                component,
                route,
            } => site.len() + component.len() + route.len(),
            Self::FileOfNuxt { address } => address.len(),
        }
    }
}

impl LaterData {
    pub(crate) fn see(
        &mut self,
        response: &Response,
        found_in: FoundIn,
        framework: Framework,
        payload: &Payload,
    ) {
        if let Some(who) = who_is(response, found_in, framework, payload) {
            self.take_what_came(&who, payload);
        }
        match framework {
            Framework::Inertia | Framework::Nuxt => {
                let waiting = Waiting {
                    position: response.position,
                    framework,
                };
                self.wait_for(
                    who_will_bring(response, framework, payload),
                    payload,
                    waiting,
                );
            }
            Framework::Livewire | Framework::NextPagesRouter => {}
        }
    }

    fn take_what_came(&mut self, who: &WhoBringsIt, payload: &Payload) {
        let Some(names) = self.wanted.get_mut(who) else {
            return;
        };
        let came: Vec<_> = names
            .keys()
            .filter(|name| match who {
                WhoBringsIt::PageOfInertia { .. } => inertia::has_the_prop(&payload.content, name),
                WhoBringsIt::FileOfNuxt { .. } => true,
            })
            .cloned()
            .collect();
        for name in came {
            for page in names.remove(&name).unwrap_or_default() {
                if let Some(missing) = self.missing.get_mut(&page) {
                    one_less(missing, &name);
                }
            }
        }
    }

    fn wait_for(&mut self, who: Option<WhoBringsIt>, payload: &Payload, waiting: Waiting) {
        let names = &payload.left_out.asked_for_later;
        if names.is_empty() {
            return;
        }
        let of_the_names: usize = names.iter().map(String::len).sum();
        let of_who = who.as_ref().map_or(0, WhoBringsIt::bytes);
        if !self.spend(2 * of_the_names + of_who + BYTES_AROUND_A_NAME * names.len()) {
            self.missing.remove(&waiting);
            return;
        }
        let missing = self.missing.entry(waiting).or_default();
        for name in names {
            *missing.entry(name.clone()).or_default() += 1;
        }
        let Some(who) = who else {
            return;
        };
        let wanted = self.wanted.entry(who).or_default();
        if wanted.len() + names.len() <= MOST_NAMES_WAITED_FROM_ONE_PLACE {
            for name in names {
                if !also_asks_for_a_part_of(name, names) {
                    wanted.entry(name.clone()).or_default().push(waiting);
                }
            }
        }
    }

    pub fn may_still_complete(
        &mut self,
        position: usize,
        examination: &ResponseExamination,
    ) -> bool {
        let waiting = Framework::ALL.map(|framework| Waiting {
            position,
            framework,
        });
        if !waiting.iter().any(|page| self.missing.contains_key(page)) {
            return false;
        }
        let names: usize = examination
            .frameworks()
            .iter()
            .map(|examined| examined.left_out.bytes(BYTES_AROUND_A_NAME))
            .sum();
        if self.spend(BYTES_AROUND_A_PAGE + names) {
            return true;
        }
        for page in waiting {
            self.missing.remove(&page);
        }
        false
    }

    pub fn settle(&self, position: usize, examination: &mut ResponseExamination, rules: &Rules) {
        for examined in examination.frameworks_mut() {
            let waiting = Waiting {
                position,
                framework: examined.framework,
            };
            if let Some(missing) = self.missing.get(&waiting) {
                let still_missing = LeftOut {
                    asked_for_later: missing.keys().cloned().collect(),
                    failed_on_the_server: BTreeSet::new(),
                };
                examined.left_out.asked_for_later = still_missing
                    .hiding(|name| rules.take_for_data(name))
                    .with_only_the_route_of_an_address(examined.framework, rules)
                    .asked_for_later;
            }
        }
    }

    fn spend(&mut self, bytes: usize) -> bool {
        self.bytes = self.bytes.saturating_add(bytes);
        self.bytes <= MOST_BYTES_KEPT
    }
}

fn one_less(missing: &mut BTreeMap<String, usize>, name: &str) {
    if let Some(places) = missing.get_mut(name) {
        *places -= 1;
        if *places == 0 {
            missing.remove(name);
        }
    }
}

fn also_asks_for_a_part_of(name: &str, names: &BTreeSet<String>) -> bool {
    let inside = format!("{name}.");
    let from_there = (Bound::Included(inside.as_str()), Bound::Unbounded);
    names
        .range::<str, _>(from_there)
        .next()
        .is_some_and(|other| other.starts_with(&inside))
}

fn who_is(
    response: &Response,
    found_in: FoundIn,
    framework: Framework,
    payload: &Payload,
) -> Option<WhoBringsIt> {
    match (framework, found_in) {
        (Framework::Inertia, FoundIn::APage | FoundIn::AnAnswer) => {
            page_of_inertia(response, payload)
        }
        (Framework::Nuxt, FoundIn::AnAnswer) if nuxt::has_the_data(&payload.content) => {
            let address = normalize(response.url.as_deref()?);
            Some(WhoBringsIt::FileOfNuxt { address })
        }
        (
            Framework::Nuxt | Framework::Livewire | Framework::NextPagesRouter,
            FoundIn::APage | FoundIn::AnAnswer,
        ) => None,
    }
}

fn who_will_bring(
    response: &Response,
    framework: Framework,
    payload: &Payload,
) -> Option<WhoBringsIt> {
    match framework {
        Framework::Inertia => page_of_inertia(response, payload),
        Framework::Nuxt => {
            let cited = payload.address_of_the_data.as_deref()?;
            let address = normalize(&resolve(cited, response.site()?)?);
            Some(WhoBringsIt::FileOfNuxt { address })
        }
        Framework::Livewire | Framework::NextPagesRouter => None,
    }
}

fn page_of_inertia(response: &Response, payload: &Payload) -> Option<WhoBringsIt> {
    Some(WhoBringsIt::PageOfInertia {
        site: response.site()?.to_ascii_lowercase(),
        component: inertia::component(&payload.content)?.to_owned(),
        route: payload.route.clone()?,
    })
}

fn resolve(cited: &str, site: &str) -> Option<String> {
    if cited.starts_with("//") {
        let (scheme, _) = site.split_once("//")?;
        return Some(format!("{scheme}{cited}"));
    }
    if cited.starts_with('/') {
        return Some(format!("{site}{cited}"));
    }
    ["http://", "https://"]
        .iter()
        .any(|start| cited.starts_with(start))
        .then(|| cited.to_owned())
}

fn normalize(url: &str) -> String {
    let url = url.split('#').next().unwrap_or_default();
    let start_of_the_host = url.find("://").map_or(0, |scheme| scheme + "://".len());
    let host = url[start_of_the_host..].split(['/', '?']).next();
    let (site, rest) = url.split_at(start_of_the_host + host.map_or(0, str::len));
    let encoded = rest.bytes().map(|byte| {
        if byte.is_ascii() && !SIGNS_THE_BROWSER_ENCODES.contains(&byte) {
            char::from(byte).to_string()
        } else {
            format!("%{byte:02X}")
        }
    });
    iter::once(site.to_ascii_lowercase())
        .chain(encoded)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::har::Body;
    use crate::outcome::{Status, Verdict};
    use crate::response::examine_response;

    fn page_object(names: &str, props: &str) -> String {
        format!(
            r#"{{"component":"A","url":"/a","props":{{{props}}},"deferredProps":{{"default":[{names}]}}}}"#
        )
    }

    fn examine_all(answers: &[(&str, String)]) -> Vec<(Status, BTreeSet<String>)> {
        let rules = Rules::of_the_project().unwrap();
        let mut later = LaterData::default();
        let mut examined: Vec<_> = answers
            .iter()
            .zip(1..)
            .map(|((media_type, body), position)| {
                let response = Response {
                    position,
                    url: Some("https://loja.exemplo/a".to_owned()),
                    status: Some(200),
                    media_type: Some((*media_type).to_owned()),
                    body: Body::Read(body.clone().into_bytes()),
                    ..Response::default()
                };
                examine_response(&response, (&rules).into(), &mut later)
            })
            .collect();
        examined
            .iter_mut()
            .zip(1..)
            .map(|(examination, position)| {
                later.settle(position, examination, &rules);
                let names = &examination.frameworks()[0].left_out.asked_for_later;
                let names = names.clone();
                let Verdict::Counted(outcome) = Verdict::of(examination) else {
                    panic!("não conta");
                };
                (outcome.status, names)
            })
            .collect()
    }

    fn missing_after(names: &str, props: &str) -> Vec<String> {
        let answers = [
            ("application/json", page_object(names, "")),
            ("application/json", page_object("", props)),
        ];
        let (_, names) = examine_all(&answers).swap_remove(0);
        names.into_iter().collect()
    }

    #[test]
    fn a_name_with_dots_is_looked_for_inside_the_props() {
        for (props, missing) in [
            (r#""auth":{"user":{"notes":[]}}"#, &[][..]),
            (r#""auth.user.notes":1"#, &[]),
            (r#""auth":{"user":{}}"#, &["auth.user.notes"]),
            (r#""auth":{"user":"notes"}"#, &["auth.user.notes"]),
            (r#""notes":[]"#, &["auth.user.notes"]),
        ] {
            assert_eq!(
                missing_after(r#""auth.user.notes""#, props),
                missing,
                "{props}"
            );
        }
    }

    #[test]
    fn a_part_of_a_name_that_is_also_awaited_is_not_the_whole_of_it() {
        let names = r#""auth","auth.notes""#;
        for (props, missing) in [
            (r#""auth":{"notes":[]}"#, &["auth"][..]),
            (r#""auth":{"notes":[],"user":1}"#, &["auth"]),
            (r#""auth":{"user":1}"#, &["auth", "auth.notes"]),
        ] {
            assert_eq!(missing_after(names, props), missing, "{props}");
        }
        let beside = r#""auth","auth-x","authors""#;
        let props = r#""auth":1,"auth-x":1,"authors":1"#;
        assert_eq!(missing_after(beside, props), [""; 0]);
    }

    #[test]
    fn a_name_that_is_data_stays_hidden_while_it_is_missing() {
        let names = r#""ana@loja.exemplo","orders","https://loja.exemplo/pedidos/88121?a=1""#;
        assert_eq!(
            missing_after(names, r#""orders":[]"#),
            ["https://loja.exemplo/pedidos/…", "…"]
        );
        assert_eq!(
            missing_after(names, r#""ana@loja.exemplo":1,"orders":[]"#).len(),
            1
        );
    }

    #[test]
    fn the_data_of_one_framework_does_not_complete_the_other() {
        let lazy = include_str!("../../../testdata/livewire/livewire-4-lazy-safe.html");
        let script = r#"<script data-page="app" type="application/json">"#;
        let both = lazy.replace(
            "</html>",
            &format!("{script}{}</script></html>", page_object(r#""orders""#, "")),
        );
        let answers = [
            ("text/html", both),
            ("application/json", page_object("", r#""orders":[]"#)),
        ];
        let statuses: Vec<_> = examine_all(&answers)
            .into_iter()
            .map(|(status, _)| status)
            .collect();
        assert_eq!(statuses, [Status::InPart, Status::Read]);
    }

    #[test]
    fn a_page_that_waits_for_more_than_a_hundred_names_stays_in_part() {
        for (count, is_complete) in [(100, true), (101, false)] {
            let names: Vec<_> = (0..count).map(|name| format!("\"a{name}\"")).collect();
            let props: Vec<_> = names.iter().map(|name| format!("{name}:1")).collect();
            let missing = missing_after(&names.join(","), &props.join(","));
            assert_eq!(missing.is_empty(), is_complete, "{count}");
        }
    }

    #[test]
    fn after_sixteen_mebibytes_no_other_page_waits() {
        let mut later = LaterData::default();
        let of_a_page = |route: String| Payload {
            content: json!({"component": "A", "props": {}}),
            route: Some(route),
            data_starts_at: &[],
            left_out: LeftOut {
                asked_for_later: BTreeSet::from(["orders".to_owned()]),
                failed_on_the_server: BTreeSet::new(),
            },
            address_of_the_data: None,
        };
        let mebibytes = |count: usize| "a".repeat(count * 1024 * 1024);
        for (position, route, waits) in [
            (1, mebibytes(15), true),
            (2, mebibytes(2), false),
            (3, "/a".to_owned(), false),
        ] {
            let response = Response {
                position,
                url: Some("https://loja.exemplo/a".to_owned()),
                ..Response::default()
            };
            let payload = of_a_page(route);
            later.see(&response, FoundIn::APage, Framework::Inertia, &payload);
            let examination = ResponseExamination::Nothing;
            let may_wait = later.may_still_complete(position, &examination);
            assert_eq!(may_wait, waits, "{position}");
        }
    }

    #[test]
    fn all_that_a_page_keeps_counts_for_the_limit() {
        let rules = Rules::of_the_project().unwrap();
        let failed: Vec<_> = (0..70_000).map(|name| format!("\"a{name}\"")).collect();
        for (failed, may_wait) in [("", true), (failed.join(",").as_str(), false)] {
            let body = format!(
                r#"{{"component":"A","url":"/a","props":{{}},"deferredProps":{{"a":["b"]}},"rescuedProps":[{failed}]}}"#
            );
            let response = Response {
                position: 1,
                url: Some("https://loja.exemplo/a".to_owned()),
                media_type: Some("application/json".to_owned()),
                body: Body::Read(body.into_bytes()),
                ..Response::default()
            };
            let mut later = LaterData::default();
            let examination = examine_response(&response, (&rules).into(), &mut later);
            assert_eq!(later.may_still_complete(1, &examination), may_wait);
        }
    }
}
