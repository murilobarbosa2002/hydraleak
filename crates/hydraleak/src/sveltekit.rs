use serde_json::Value;

use crate::devalue;

const KINDS_WITH_DATA: [&str; 4] = ["success", "failure", "result", "redirect"];
const TEXTS_WITH_DATA: [&str; 4] = ["data", "result", "refreshes", "reconnects"];

pub fn is_an_answer_with_data(content: &Value) -> bool {
    let kind = content["type"].as_str().unwrap_or_default();
    KINDS_WITH_DATA.contains(&kind)
        && TEXTS_WITH_DATA.iter().any(|name| {
            content[name]
                .as_str()
                .is_some_and(devalue::is_a_list_of_positions)
        })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const LIST: &str = r#"[{"email":1,"password":2},"ana@loja.exemplo","inventada-1"]"#;

    #[test]
    fn the_answer_of_an_action_and_of_a_remote_function_is_known_in_every_version() {
        for answer in [
            json!({"type": "success", "status": 200, "data": LIST}),
            json!({"type": "success", "status": 200, "location": "/entrar", "data": LIST}),
            json!({"type": "failure", "status": 400, "data": LIST}),
            json!({"type": "result", "data": LIST}),
            json!({"type": "result", "result": LIST}),
            json!({"type": "result", "result": "-1", "refreshes": LIST}),
            json!({"type": "redirect", "location": "/conta", "refreshes": LIST}),
            json!({"type": "result", "result": "-1", "reconnects": LIST}),
            json!({"type": "redirect", "location": "/conta", "reconnects": LIST}),
        ] {
            assert!(is_an_answer_with_data(&answer), "{answer}");
        }
    }

    #[test]
    fn an_answer_without_data_and_the_one_of_another_api_are_common_json() {
        for answer in [
            json!({"type": "success", "status": 204, "data": "-1"}),
            json!({"type": "success", "status": 204, "location": "/entrar"}),
            json!({"type": "redirect", "status": 303, "location": "/conta"}),
            json!({"type": "error", "error": {"message": "a"}}),
            json!({"type": "error", "data": LIST}),
            json!({"type": "success", "status": 200, "data": r#"[{"email":"ana@loja.exemplo"}]"#}),
            json!({"type": "success", "status": 200, "data": r#"{"email":1}"#}),
            json!({"type": "success", "status": 200, "data": "salvo"}),
            json!({"type": "success", "status": 200, "data": [{"email": 1}, "a"]}),
            json!({"type": "result", "result": "[1] feito"}),
            json!({"status": 200, "data": LIST}),
            json!([{"type": "success", "data": LIST}]),
            json!(LIST),
        ] {
            assert!(!is_an_answer_with_data(&answer), "{answer}");
        }
    }
}
