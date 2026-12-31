use serde_json::{Map, Value, json};

use crate::devalue::{Start, TextWithJson, Unfolded, Unfolder};
use crate::extraction::{Extraction, LeftOut, Payload, Unreadable};
use crate::html_pieces::{Piece, Tag, read_pieces};
use crate::javascript_literal::write_as_json;
use crate::json_reader::JsonReader;

const ID_OF_THE_DATA: &str = "__NUXT_DATA__";
const ATTRIBUTE_OF_THE_DATA: &str = "data-nuxt-data";
const ADDRESS_OF_THE_DATA: &str = "data-src";
const FILE_OF_THE_DATA: &str = "_payload";
pub(crate) const START_OF_THE_CONFIG: &str = "window.__NUXT__={};window.__NUXT__.config=";
const CONFIG: &str = "config";
const DATA: &str = "data";
const ERROR: &str = "error";
const STATE: &str = "state";
const PREFIX_OF_USE_STATE: &str = "$s";
const WHERE_THE_DATA_STARTS: &[&[&str]] = &[
    &[DATA],
    &[STATE],
    &["pinia"],
    &[ERROR],
    &["_errors"],
    &[CONFIG, "public"],
];
const PROPS_OF_A_SERVER_COMPONENT: &[&str] = &["params", "props"];
const TEXTS_WITH_JSON: &[TextWithJson] = &[
    TextWithJson {
        start: Start::Type("Island"),
        path: PROPS_OF_A_SERVER_COMPONENT,
    },
    TextWithJson {
        start: Start::Field("__nuxt_island"),
        path: PROPS_OF_A_SERVER_COMPONENT,
    },
    TextWithJson {
        start: Start::Root,
        path: &[ERROR, DATA],
    },
];

type Reading = Result<Payload, Unreadable>;

#[must_use]
pub fn extract(html: &str) -> Extraction {
    let mut json = JsonReader::new();
    let mut unfolder = Unfolder::new(TEXTS_WITH_JSON);
    let mut readings = Vec::new();
    let mut configs = Vec::new();
    read_pieces(html, |piece| match piece {
        Piece::Script(tag, list) if holds_the_data(&tag) => {
            let address = tag.attribute(ADDRESS_OF_THE_DATA);
            let list = json.read(&list);
            readings.extend(read_data(list, address.as_deref(), &mut unfolder));
        }
        Piece::Script(_, code) => {
            if let Some(literal) = code.trim().strip_prefix(START_OF_THE_CONFIG) {
                configs.push(read_config(literal, &mut json));
            }
        }
        Piece::CutScript(tag, code)
            if holds_the_data(&tag) || code.trim().starts_with(START_OF_THE_CONFIG) =>
        {
            readings.push(Err(Unreadable::CutShort));
        }
        Piece::CutTag(tag)
            if tag.contains(ID_OF_THE_DATA) || tag.contains(ATTRIBUTE_OF_THE_DATA) =>
        {
            readings.push(Err(Unreadable::CutShort));
        }
        Piece::Tag(_) | Piece::CutScript(..) | Piece::CutTag(_) => {}
    });
    let is_missing_the_data = readings.is_empty() && !configs.is_empty();
    add_configs(configs, &mut readings);
    if is_missing_the_data {
        readings.push(Err(Unreadable::CutShort));
    }
    Extraction::of(readings)
}

pub fn is_a_file_of_the_data(path: &str, extension: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or_default();
    let hash = name
        .strip_prefix(FILE_OF_THE_DATA)
        .and_then(|name| name.strip_suffix(extension));
    hash.is_some_and(|hash| {
        hash.is_empty()
            || hash
                .strip_prefix('.')
                .is_some_and(|hash| hash.bytes().all(|sign| sign.is_ascii_alphanumeric()))
    })
}

pub fn has_the_data(content: &Value) -> bool {
    content[DATA].is_object()
}

pub fn read_file(list: Value) -> Vec<Reading> {
    read_data(Ok(list), None, &mut Unfolder::new(TEXTS_WITH_JSON))
}

fn holds_the_data(script: &Tag) -> bool {
    script.attribute(ATTRIBUTE_OF_THE_DATA).is_some()
        || script
            .attribute("id")
            .is_some_and(|id| id == ID_OF_THE_DATA)
}

fn read_data(
    list: Result<Value, Unreadable>,
    address: Option<&str>,
    unfolder: &mut Unfolder,
) -> Vec<Reading> {
    match list.and_then(|list| unfolder.unfold(list)) {
        Ok(Unfolded { content, cut }) if content.is_object() => {
            let payload = read_content(content, address);
            [Some(Ok(payload)), cut.map(Err)]
                .into_iter()
                .flatten()
                .collect()
        }
        Ok(Unfolded { cut, .. }) => vec![Err(cut.unwrap_or(Unreadable::UnexpectedShape))],
        Err(reason) => vec![Err(reason)],
    }
}

fn read_content(mut content: Value, address: Option<&str>) -> Payload {
    if let Some(state) = content.get_mut(STATE).and_then(Value::as_object_mut) {
        remove_the_prefix_of_use_state(state);
    }
    let address = address.filter(|_| content.get(DATA).is_none());
    let without_the_query = address.and_then(|address| address.split(['?', '#']).next());
    let mut left_out = LeftOut::default();
    left_out
        .asked_for_later
        .extend(without_the_query.map(str::to_owned));
    Payload {
        left_out,
        address_of_the_data: address.map(str::to_owned),
        ..payload_with(content)
    }
}

fn payload_with(content: Value) -> Payload {
    Payload {
        route: content["path"].as_str().map(str::to_owned),
        content,
        data_starts_at: WHERE_THE_DATA_STARTS,
        left_out: LeftOut::default(),
        address_of_the_data: None,
    }
}

fn remove_the_prefix_of_use_state(state: &mut Map<String, Value>) {
    let with_the_prefix: Vec<_> = state
        .keys()
        .filter(|name| name.starts_with(PREFIX_OF_USE_STATE))
        .cloned()
        .collect();
    for name in with_the_prefix {
        let given = &name[PREFIX_OF_USE_STATE.len()..];
        if given.is_empty() || state.contains_key(given) {
            continue;
        }
        if let Some(value) = state.remove(&name) {
            state.insert(given.to_owned(), value);
        }
    }
}

fn read_config(literal: &str, json: &mut JsonReader) -> Result<Value, Unreadable> {
    json.read(&write_as_json(literal).ok_or(Unreadable::UnexpectedShape)?)
}

fn add_configs(configs: Vec<Result<Value, Unreadable>>, readings: &mut Vec<Reading>) {
    let mut content_without_one = readings
        .iter_mut()
        .flatten()
        .filter_map(|payload| payload.content.as_object_mut())
        .find(|fields| !fields.contains_key(CONFIG));
    let mut alone = Vec::new();
    for config in configs {
        match config.map(|config| (config, content_without_one.take())) {
            Ok((config, Some(fields))) => {
                fields.insert(CONFIG.to_owned(), config);
            }
            Ok((config, None)) => alone.push(Ok(payload_with(json!({ CONFIG: config })))),
            Err(reason) => alone.push(Err(reason)),
        }
    }
    readings.append(&mut alone);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const LEAKY: &str = include_str!("../../../testdata/nuxt/nuxt-3-leaky.html");
    const SAFE: &str = include_str!("../../../testdata/nuxt/nuxt-4-safe.html");
    const CACHED: &str = include_str!("../../../testdata/nuxt/nuxt-3-cached-safe.html");
    const SERVER_COMPONENT: &str =
        include_str!("../../../testdata/nuxt/nuxt-4-server-component-leaky.html");
    const CONFIG_SCRIPT: &str =
        r#"<script>window.__NUXT__={};window.__NUXT__.config={public:{a:"b"},app:{}}</script>"#;

    fn data_script(attributes: &str, list: &Value) -> String {
        format!(r#"<script type="application/json" {attributes}>{list}</script>"#)
    }

    fn page_with(list: &Value) -> String {
        data_script(r#"id="__NUXT_DATA__""#, list)
    }

    fn read_all(html: &str) -> Vec<Result<Payload, Unreadable>> {
        let Extraction::Recognized(readings) = extract(html) else {
            panic!("a página não foi reconhecida: {html}");
        };
        readings
    }

    fn read_only_payload(html: &str) -> Payload {
        let mut readings = read_all(html);
        assert_eq!(readings.len(), 1, "{html}");
        readings.pop().unwrap().unwrap()
    }

    fn reasons(html: &str) -> Vec<Option<Unreadable>> {
        read_all(html).into_iter().map(Result::err).collect()
    }

    fn asked_for_later(html: &str) -> Vec<String> {
        let left_out = read_only_payload(html).left_out;
        assert!(left_out.failed_on_the_server.is_empty());
        left_out.asked_for_later.into_iter().collect()
    }

    #[test]
    fn the_payload_of_the_lab_is_the_data_with_the_public_config() {
        let payload = read_only_payload(LEAKY);
        assert_eq!(payload.route.as_deref(), Some("/account"));
        assert_eq!(payload.left_out, LeftOut::default());
        let content = payload.content;
        let of_the_page = &content["data"]["$fyRCa5Cs-28W6lmeGPCuxrez96sTZuH4XFNKcNIGY7ks"];
        assert_eq!(of_the_page["user"]["email"], "ana@loja.exemplo");
        assert_eq!(
            content["state"],
            json!({"accessToken": "token-ficticio-do-lab-do-nuxt"})
        );
        assert_eq!(
            content["config"]["public"],
            json!({"shopName": "Loja Exemplo"})
        );
    }

    #[test]
    fn the_tag_is_known_by_its_id_or_by_its_attribute() {
        let list = json!([{"data": 1}, {"a": 2}, "b"]);
        for attributes in [
            r#"id="__NUXT_DATA__" data-ssr="true""#,
            r#"data-nuxt-data="loja" data-ssr="true""#,
            r#"data-nuxt-data="nuxt-app" data-ssr="true" id="__NUXT_DATA__""#,
        ] {
            let payload = read_only_payload(&data_script(attributes, &list));
            assert_eq!(payload.content, json!({"data": {"a": "b"}}), "{attributes}");
        }
    }

    #[test]
    fn a_page_without_the_tag_is_from_another_framework() {
        for page in [
            "",
            "<p>__NUXT_DATA__</p>",
            r#"<div id="__nuxt"></div>"#,
            r#"<div id="__NUXT_DATA__">[{"data":1},{}]</div>"#,
            r#"<script type="application/json" data-nuxt-logs="nuxt-app">[[]]</script>"#,
            "<script>window.__NUXT__={}</script>",
            r#"<script>window.__NUXT__={data:[{password:"a1"}],config:{}}</script>"#,
            include_str!("../../../testdata/next-pages-router/next-16-leaky.html"),
        ] {
            assert_eq!(extract(page), Extraction::AnotherFramework, "{page}");
        }
    }

    #[test]
    fn the_prefix_of_use_state_is_not_part_of_the_name() {
        for (written, read) in [
            (json!({"$stoken": 2}), json!({"token": "a1"})),
            (json!({"$s$aBcDeFgHiJ": 2}), json!({"$aBcDeFgHiJ": "a1"})),
            (
                json!({"$s": 2, "store": 2}),
                json!({"$s": "a1", "store": "a1"}),
            ),
            (
                json!({"$stoken": 2, "token": 3}),
                json!({"$stoken": "a1", "token": "b2"}),
            ),
        ] {
            let page = page_with(&json!([{"state": 1}, written, "a1", "b2"]));
            assert_eq!(read_only_payload(&page).content["state"], read, "{written}");
        }
        let elsewhere = page_with(&json!([{"data": 1}, {"$stoken": 2}, "a1"]));
        assert_eq!(
            read_only_payload(&elsewhere).content["data"],
            json!({"$stoken": "a1"})
        );
    }

    #[test]
    fn the_address_of_the_data_is_said_when_they_are_not_in_the_page() {
        assert_eq!(asked_for_later(CACHED), ["/cached-account/_payload.json"]);
        assert_eq!(asked_for_later(SAFE), [""; 0]);
        let empty = json!([{"serverRendered": 1}, true]);
        for (address, shown) in [
            ("/a/_payload.json?_b=lab", "/a/_payload.json"),
            (
                "https://cdn.loja.exemplo/_payload.json?token=a1&amp;page=2#b",
                "https://cdn.loja.exemplo/_payload.json",
            ),
            ("/_payload.json#a?b", "/_payload.json"),
        ] {
            let attributes = format!(r#"data-nuxt-data="a" data-src="{address}""#);
            let page = data_script(&attributes, &empty);
            assert_eq!(asked_for_later(&page), [shown], "{address}");
        }
        let with_data = data_script(
            r#"data-nuxt-data="a" data-src="/_payload.json""#,
            &json!([{"data": 1}, {}]),
        );
        assert_eq!(asked_for_later(&with_data), [""; 0]);
    }

    #[test]
    fn the_config_is_read_wherever_it_is_in_the_page() {
        let data = page_with(&json!([{"path": 1}, "/"]));
        for page in [
            format!("{CONFIG_SCRIPT}{data}"),
            format!("{data}{CONFIG_SCRIPT}"),
            format!("{data}{CONFIG_SCRIPT}").replace("<script>", "<script>\n "),
        ] {
            assert_eq!(
                read_only_payload(&page).content,
                json!({"path": "/", "config": {"public": {"a": "b"}, "app": {}}})
            );
        }
    }

    #[test]
    fn a_config_without_a_place_in_the_data_is_examined_alone() {
        let config = json!({"public": {"a": "b"}, "app": {}});
        let with_its_own = page_with(&json!([{"config": 1}, "x"]));
        let without_one = page_with(&json!([{"path": 1}, "/"]));
        for (page, expected) in [
            (
                [CONFIG_SCRIPT, &with_its_own].concat(),
                [json!({"config": "x"}), json!({"config": config})],
            ),
            (
                [CONFIG_SCRIPT, &without_one, CONFIG_SCRIPT].concat(),
                [
                    json!({"path": "/", "config": config}),
                    json!({"config": config}),
                ],
            ),
        ] {
            let contents: Vec<_> = read_all(&page)
                .into_iter()
                .map(|reading| reading.unwrap().content)
                .collect();
            assert_eq!(contents, expected, "{page}");
        }
    }

    #[test]
    fn a_config_that_is_not_a_simple_literal_is_a_failure_that_does_not_hide_the_data() {
        let config = "<script>window.__NUXT__={};window.__NUXT__.config=(function(a){a.a=1;return {public:a}}({}))</script>";
        let page = [config, &page_with(&json!([{"path": 1}, "/"]))].concat();
        assert_eq!(reasons(&page), [None, Some(Unreadable::UnexpectedShape)]);
    }

    #[test]
    fn a_page_with_the_config_and_without_the_data_was_not_read() {
        assert_eq!(reasons(CONFIG_SCRIPT), [None, Some(Unreadable::CutShort)]);
    }

    #[test]
    fn what_was_cut_from_the_payload_is_a_failure_that_does_not_hide_the_rest() {
        let page = page_with(&json!([{"data": 1, "state": 99}, {"password": 2}, "a1"]));
        let readings = read_all(&page);
        assert_eq!(
            readings[0].as_ref().unwrap().content["data"],
            json!({"password": "a1"})
        );
        assert_eq!(readings[1], Err(Unreadable::UnexpectedShape));
        assert_eq!(readings.len(), 2);
    }

    #[test]
    fn a_payload_that_cannot_be_read_says_why() {
        for (list, reason) in [
            ("", Unreadable::CutShort),
            (r#"[{"data":1}"#, Unreadable::CutShort),
            (r"[{data:1}]", Unreadable::InvalidJson),
            ("[]", Unreadable::UnexpectedShape),
            ("{}", Unreadable::UnexpectedShape),
            (r#"["a"]"#, Unreadable::UnexpectedShape),
            ("[[]]", Unreadable::UnexpectedShape),
            (r#"[["Ref",0]]"#, Unreadable::TooDeep),
        ] {
            let page = format!(r#"<script id="__NUXT_DATA__">{list}</script>"#);
            assert_eq!(reasons(&page), [Some(reason)], "{list}");
        }
    }

    #[test]
    fn a_page_cut_inside_a_script_of_the_framework_says_so() {
        for page in [
            r#"<script type="application/json" data-nuxt-data="nux"#,
            r#"<script type="application/json" id="__NUXT_DATA__" da"#,
            r#"<script type="application/json" id="__NUXT_DATA__">[{"data":1},{"#,
        ] {
            assert_eq!(reasons(page), [Some(Unreadable::CutShort)], "{page}");
        }
        let in_the_config = "<script>window.__NUXT__={};window.__NUXT__.config={public:{a:1";
        assert_eq!(reasons(in_the_config), [Some(Unreadable::CutShort)]);
    }

    #[test]
    fn a_page_cut_after_the_mark_is_a_failure_until_the_payload_ends() {
        let mark = SAFE.find(START_OF_THE_CONFIG).unwrap() + START_OF_THE_CONFIG.len();
        let last = SAFE.rfind("</script>").unwrap() + "</script>".len();
        for end in (mark..last).filter(|end| SAFE.is_char_boundary(*end)) {
            let reasons = reasons(&SAFE[..end]);
            assert!(
                reasons.contains(&Some(Unreadable::CutShort)),
                "corte em {end}"
            );
        }
        for end in last..=SAFE.len() {
            assert_eq!(extract(&SAFE[..end]), extract(SAFE), "corte em {end}");
        }
    }

    #[test]
    fn the_user_of_a_server_component_is_not_left_inside_a_text() {
        let content = read_only_payload(SERVER_COMPONENT).content;
        let components = content["data"].as_object().unwrap();
        let component = components.values().next().unwrap();
        assert_eq!(
            component["params"]["props"]["user"]["email"],
            "ana@loja.exemplo"
        );
        let without_the_type =
            SERVER_COMPONENT.replace(r#"["Island",4]"#, r#"{"__nuxt_island":4}"#);
        assert_ne!(without_the_type, SERVER_COMPONENT);
        let content = read_only_payload(&without_the_type).content;
        let components = content["data"].as_object().unwrap();
        let component = &components.values().next().unwrap()["__nuxt_island"];
        assert_eq!(
            component["params"]["props"]["user"]["email"],
            "ana@loja.exemplo"
        );
    }

    #[test]
    fn the_data_of_the_error_page_of_nuxt_3_is_not_left_inside_a_text() {
        let list = json!([
            ["ShallowReactive", 1],
            {"path": 2, "error": 3},
            "/conta",
            ["null", "url", 2, "statusCode", 4, "message", 5, "data", 6],
            500,
            "Falhou",
            r#"{"user":{"email":"ana@loja.exemplo"}}"#
        ]);
        let content = read_only_payload(&page_with(&list)).content;
        assert_eq!(
            content["error"]["data"]["user"]["email"],
            "ana@loja.exemplo"
        );
    }

    #[test]
    fn the_limits_are_for_all_the_tags_of_the_page() {
        let page = page_with(&json!([{"data": 1}, vec![2; 6], "x".repeat(1024 * 1024)]));
        assert_eq!(reasons(&page), [None]);
        assert_eq!(
            reasons(&[page.as_str(), &page].concat()),
            [None, None, Some(Unreadable::TooLarge)]
        );
        let long = page_with(&json!([{"path": 1}, "x".repeat(6 * 1024 * 1024)]));
        assert_eq!(
            reasons(&[long.as_str(), &long].concat()),
            [None, Some(Unreadable::TooLarge)]
        );
    }
}
