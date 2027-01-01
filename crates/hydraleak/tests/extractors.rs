use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use hydraleak::extraction::Extraction;
use hydraleak::findings::PageSearch;
use hydraleak::framework::Framework;
use hydraleak::json_in_text::TextOpener;
use hydraleak::places::pick_from_places;
use hydraleak::rules::Rules;
use serde_json::json;

fn read_saved_pages() -> BTreeMap<String, Vec<(String, String)>> {
    let saved_pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let name_of = |path: &Path| path.file_name().unwrap().to_str().unwrap().to_owned();
    fs::read_dir(saved_pages)
        .unwrap()
        .map(|folder| {
            let folder = folder.unwrap().path();
            let pages = fs::read_dir(&folder)
                .unwrap()
                .map(|page| {
                    let page = page.unwrap().path();
                    (name_of(&page), fs::read_to_string(&page).unwrap())
                })
                .collect();
            (name_of(&folder), pages)
        })
        .collect()
}

#[test]
fn every_folder_of_saved_pages_has_an_extractor_and_the_reverse() {
    let folders: Vec<String> = read_saved_pages().into_keys().collect();
    let mut known = Framework::ALL.map(Framework::id);
    known.sort_unstable();
    assert_eq!(folders, known);
}

#[test]
fn each_page_is_recognized_only_by_the_extractor_of_its_framework() {
    for (folder, pages) in read_saved_pages() {
        for (name, html) in pages {
            for framework in Framework::ALL {
                let is_recognized = framework.extract(&html) != Extraction::AnotherFramework;
                assert_eq!(
                    is_recognized,
                    framework.id() == folder,
                    "{folder}/{name} com {framework:?}"
                );
            }
        }
    }
}

fn read_paths_of_the_props(framework: Framework, page: &str) -> Vec<String> {
    let page = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(framework.id())
        .join(page);
    let html = fs::read_to_string(page).unwrap();
    let Extraction::Recognized(readings) = framework.extract(&html) else {
        panic!("a página não foi reconhecida");
    };
    let content = &readings[0].as_ref().unwrap().content;
    pick_from_places(content, &mut TextOpener::default(), |place| {
        Some(place.path()).filter(|path| path.starts_with("props."))
    })
    .unwrap()
}

#[test]
fn the_leaky_pages_of_inertia_have_the_whole_user_in_two_places() {
    let expected = [
        "props.errors",
        "props.orders",
        "props.orders[0]",
        "props.orders[0].customer",
        "props.orders[0].customer.document",
        "props.orders[0].customer.email",
        "props.orders[0].customer.id",
        "props.orders[0].customer.is_admin",
        "props.orders[0].customer.name",
        "props.orders[0].customer.password",
        "props.orders[0].customer.remember_token",
        "props.orders[0].id",
        "props.orders[0].note",
        "props.orders[0].total",
        "props.user",
        "props.user.document",
        "props.user.email",
        "props.user.id",
        "props.user.is_admin",
        "props.user.name",
        "props.user.password",
        "props.user.remember_token",
    ];
    for page in ["adapter-2-leaky.html", "adapter-3-leaky.html"] {
        assert_eq!(
            read_paths_of_the_props(Framework::Inertia, page),
            expected,
            "{page}"
        );
    }
}

#[test]
fn the_safe_pages_of_inertia_have_only_what_the_screen_shows() {
    let expected = [
        "props.errors",
        "props.orders",
        "props.orders[0]",
        "props.orders[0].id",
        "props.orders[0].note",
        "props.orders[0].total",
        "props.user",
        "props.user.name",
    ];
    for page in ["adapter-2-safe.html", "adapter-3-safe.html"] {
        assert_eq!(
            read_paths_of_the_props(Framework::Inertia, page),
            expected,
            "{page}"
        );
    }
}

fn find_in_page(html: &str, framework: Framework) -> Vec<(String, String)> {
    let Extraction::Recognized(readings) = framework.extract(html) else {
        panic!("a página não foi reconhecida");
    };
    let rules = Rules::of_the_project().unwrap();
    let mut search = PageSearch::new((&rules).into(), html.len());
    readings
        .into_iter()
        .flat_map(|reading| {
            let payload = reading.unwrap();
            search
                .find_in(&payload.content, payload.data_starts_at)
                .unwrap()
        })
        .map(|finding| (finding.rule.id.clone(), finding.path.unwrap()))
        .collect()
}

#[test]
fn the_rules_find_nothing_in_any_safe_page_and_something_in_every_leaky_one() {
    for (folder, pages) in read_saved_pages() {
        let framework = Framework::ALL
            .into_iter()
            .find(|framework| framework.id() == folder)
            .unwrap();
        for (name, html) in pages {
            let findings = find_in_page(&html, framework);
            if name.ends_with("-safe.html") {
                assert_eq!(findings, [], "{folder}/{name}");
            } else {
                assert!(name.ends_with("-leaky.html"), "{folder}/{name}");
                assert!(!findings.is_empty(), "{folder}/{name}");
            }
        }
    }
}

#[test]
fn the_leaky_pages_of_inertia_give_these_findings() {
    let expected = [
        ("cpf-value", "props.orders[0].customer.document"),
        ("email-value", "props.orders[0].customer.email"),
        ("admin-flag", "props.orders[0].customer.is_admin"),
        ("password", "props.orders[0].customer.password"),
        ("password-hash-value", "props.orders[0].customer.password"),
        ("access-token", "props.orders[0].customer.remember_token"),
        ("cpf-value", "props.user.document"),
        ("email-value", "props.user.email"),
        ("password", "props.user.password"),
        ("password-hash-value", "props.user.password"),
        ("access-token", "props.user.remember_token"),
    ]
    .map(|(rule, path)| (rule.to_owned(), path.to_owned()));
    let mut pages = read_saved_pages().remove("inertia").unwrap();
    pages.retain(|(name, _)| name.ends_with("-leaky.html"));
    assert_eq!(pages.len(), 2);
    for (name, html) in pages {
        assert_eq!(find_in_page(&html, Framework::Inertia), expected, "{name}");
    }
}

#[test]
fn the_pages_of_next_have_the_data_inside_the_props_of_the_page() {
    let leaky = read_paths_of_the_props(Framework::NextPagesRouter, "next-16-leaky.html");
    let user = [
        "document",
        "email",
        "id",
        "is_admin",
        "name",
        "password",
        "remember_token",
    ];
    for place in ["user", "orders[0].customer"] {
        for field in user {
            let path = format!("props.pageProps.{place}.{field}");
            assert!(leaky.contains(&path), "{path}");
        }
    }
    let safe = [
        "props.__N_SSP",
        "props.pageProps",
        "props.pageProps.orders",
        "props.pageProps.orders[0]",
        "props.pageProps.orders[0].id",
        "props.pageProps.orders[0].note",
        "props.pageProps.orders[0].total",
        "props.pageProps.user",
        "props.pageProps.user.name",
    ];
    assert_eq!(
        read_paths_of_the_props(Framework::NextPagesRouter, "next-16-safe.html"),
        safe
    );
}

#[test]
fn the_leaky_page_of_next_gives_these_findings() {
    let expected = [
        ("cpf-value", "orders[0].customer.document"),
        ("email-value", "orders[0].customer.email"),
        ("admin-flag", "orders[0].customer.is_admin"),
        ("password", "orders[0].customer.password"),
        ("password-hash-value", "orders[0].customer.password"),
        ("access-token", "orders[0].customer.remember_token"),
        ("cpf-value", "user.document"),
        ("email-value", "user.email"),
        ("password", "user.password"),
        ("password-hash-value", "user.password"),
        ("access-token", "user.remember_token"),
    ]
    .map(|(rule, path)| (rule.to_owned(), format!("props.pageProps.{path}")));
    let pages = read_saved_pages().remove("next-pages-router").unwrap();
    let (_, html) = pages
        .into_iter()
        .find(|(name, _)| name == "next-16-leaky.html")
        .unwrap();
    assert_eq!(find_in_page(&html, Framework::NextPagesRouter), expected);
}

#[test]
fn the_leaky_pages_of_nuxt_give_these_findings() {
    let user = [
        ("cpf-value", "document"),
        ("email-value", "email"),
        ("password", "password"),
        ("password-hash-value", "password"),
        ("access-token", "remember_token"),
    ];
    let customer = [
        ("cpf-value", "document"),
        ("email-value", "email"),
        ("admin-flag", "is_admin"),
        ("password", "password"),
        ("password-hash-value", "password"),
        ("access-token", "remember_token"),
    ];
    let only_the_password = [
        ("password", "password"),
        ("password-hash-value", "password"),
    ];
    let pages: BTreeMap<String, String> = read_saved_pages()
        .remove("nuxt")
        .unwrap()
        .into_iter()
        .collect();
    let fetched = r#"data["…0"]"#;
    let failed_in_nuxt_3 = r#"_errors["…0"]"#;
    let failed_in_nuxt_4 = r#"_errors["$fqjc8ezqpeabi"]"#;
    let state = ("state", &[("access-token", "accessToken")][..]);
    for (name, places) in [
        (
            "nuxt-3-leaky.html",
            vec![
                (&*format!("{fetched}.orders[0].customer"), &customer[..]),
                (&format!("{fetched}.user"), &user),
                state,
            ],
        ),
        (
            "nuxt-4-leaky.html",
            vec![
                (&*format!("{fetched}.orders[0].customer"), &customer[..]),
                (&format!("{fetched}.user"), &user),
                state,
            ],
        ),
        (
            "nuxt-3-failed-leaky.html",
            vec![(&*format!("{failed_in_nuxt_3}.data.data.user"), &user[..])],
        ),
        (
            "nuxt-4-failed-leaky.html",
            vec![(&*format!("{failed_in_nuxt_4}.data.data.user"), &user[..])],
        ),
        (
            "nuxt-4-server-component-leaky.html",
            vec![(&*format!("{fetched}.params.props.user"), &user[..])],
        ),
        (
            "nuxt-4-shared-leaky.html",
            vec![("data.account.user", &only_the_password[..])],
        ),
    ] {
        let expected: Vec<_> = places
            .into_iter()
            .flat_map(|(place, found)| {
                found
                    .iter()
                    .map(move |(rule, field)| ((*rule).to_owned(), format!("{place}.{field}")))
            })
            .collect();
        assert_eq!(
            find_in_page(&pages[name], Framework::Nuxt),
            expected,
            "{name}"
        );
    }
    let leaky = pages.keys().filter(|name| name.ends_with("-leaky.html"));
    assert_eq!(leaky.count(), 6);
}

#[test]
fn a_server_component_of_nuxt_has_the_same_findings_without_its_type() {
    let page = include_str!("../../../testdata/nuxt/nuxt-4-server-component-leaky.html");
    let without_the_type = page.replace(r#"["Island",4]"#, r#"{"__nuxt_island":4}"#);
    assert_ne!(without_the_type, page);
    let expected: Vec<_> = find_in_page(page, Framework::Nuxt)
        .into_iter()
        .map(|(rule, path)| (rule, path.replace(".params.", ".__nuxt_island.params.")))
        .collect();
    assert_eq!(expected.len(), 5);
    assert_eq!(find_in_page(&without_the_type, Framework::Nuxt), expected);
}

#[test]
fn what_failed_in_nuxt_is_data_and_not_text_of_the_screen() {
    let list = json!([
        {"error": 1, "_errors": 3},
        {"data": 2},
        r#"{"user":{"email":"ana@loja.exemplo"},"errors":{"password":"A senha é obrigatória"}}"#,
        {"account": 4},
        ["NuxtError", 5],
        {"data": 6},
        {"email": 7},
        "bruno@loja.exemplo"
    ]);
    let html = format!(r#"<script id="__NUXT_DATA__">{list}</script>"#);
    let expected = [
        ("email-value", "_errors.account.data.email"),
        ("email-value", "error.data.user.email"),
    ]
    .map(|(rule, path)| (rule.to_owned(), path.to_owned()));
    assert_eq!(find_in_page(&html, Framework::Nuxt), expected);
}

#[test]
fn the_shared_object_of_nuxt_comes_out_once_with_a_date_and_a_list() {
    let html = read_saved_pages()
        .remove("nuxt")
        .unwrap()
        .into_iter()
        .find(|(name, _)| name == "nuxt-4-shared-leaky.html")
        .unwrap()
        .1;
    let Extraction::Recognized(readings) = Framework::Nuxt.extract(&html) else {
        panic!("a página não foi reconhecida");
    };
    let account = &readings[0].as_ref().unwrap().content["data"]["account"];
    assert_eq!(account["user"]["createdAt"], "2026-01-15T12:00:00.000Z");
    assert_eq!(account["user"]["roles"].as_array().unwrap().len(), 2);
    assert_eq!(
        account["orders"][0],
        json!({"id": 104, "note": "Entrega expressa", "customer": null})
    );
}

#[test]
fn the_leaky_pages_of_livewire_give_these_findings() {
    let of_the_user = |place: &str| {
        [
            ("cpf-value", "document"),
            ("email-value", "email"),
            ("password", "password"),
            ("password-hash-value", "password"),
            ("access-token", "remember_token"),
        ]
        .map(|(rule, field)| (rule.to_owned(), format!("{place}.{field}")))
    };
    let mut customer = of_the_user("data.orders[0].customer").to_vec();
    customer.insert(
        2,
        (
            "admin-flag".to_owned(),
            "data.orders[0].customer.is_admin".to_owned(),
        ),
    );
    let mut of_the_component = vec![
        (
            "email-value".to_owned(),
            "data.contacts[0].email".to_owned(),
        ),
        ("cpf-value".to_owned(), "data.form.document".to_owned()),
    ];
    of_the_component.extend(customer);
    of_the_component.extend(of_the_user("data.user"));
    of_the_component.extend([
        (
            "email-value".to_owned(),
            "effects.dispatches[0].params.user.email".to_owned(),
        ),
        (
            "access-token".to_owned(),
            "effects.dispatches[0].params.user.remember_token".to_owned(),
        ),
    ]);
    let pages: BTreeMap<String, String> = read_saved_pages()
        .remove("livewire")
        .unwrap()
        .into_iter()
        .collect();
    for version in ["livewire-3", "livewire-4"] {
        for (page, expected) in [
            ("leaky", of_the_component.clone()),
            ("wrapped-leaky", of_the_component.clone()),
            ("lazy-leaky", of_the_user("data.forMount.customer").to_vec()),
        ] {
            let name = format!("{version}-{page}.html");
            assert_eq!(
                find_in_page(&pages[&name], Framework::Livewire),
                expected,
                "{name}"
            );
        }
    }
    assert_eq!(
        find_in_page(&pages["livewire-4-slot-leaky.html"], Framework::Livewire),
        of_the_component
    );
}
