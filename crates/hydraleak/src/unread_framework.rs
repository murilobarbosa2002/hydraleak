use crate::html_pieces::{Piece, SCRIPT, Tag, read_pieces};
use crate::nuxt::START_OF_THE_CONFIG;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnreadFramework {
    NextAppRouter,
    NuxtInJavaScript,
    OldLivewire,
    SvelteKit,
    Angular,
    SolidStart,
    Leptos,
    RemixAndReactRouter,
    Astro,
    ReactOnRails,
}

enum Mark {
    Attribute(&'static str),
    TagWith(&'static str, &'static str),
    IdWith(&'static str, &'static str),
    Class(&'static str),
    ScriptId(&'static str),
    ScriptCode(&'static str),
    ScriptCodeUnlessItStartsWith(&'static str, &'static str),
}

impl UnreadFramework {
    pub const ALL: [Self; 10] = [
        Self::NextAppRouter,
        Self::NuxtInJavaScript,
        Self::OldLivewire,
        Self::SvelteKit,
        Self::Angular,
        Self::SolidStart,
        Self::Leptos,
        Self::RemixAndReactRouter,
        Self::Astro,
        Self::ReactOnRails,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::OldLivewire => "Livewire (2 ou anterior)",
            Self::NextAppRouter => "Next.js (App Router)",
            Self::NuxtInJavaScript => "Nuxt (payload em JavaScript)",
            Self::SvelteKit => "SvelteKit",
            Self::Angular => "Angular",
            Self::SolidStart => "SolidStart",
            Self::Leptos => "Leptos",
            Self::RemixAndReactRouter => "Remix e React Router",
            Self::Astro => "Astro",
            Self::ReactOnRails => "React on Rails",
        }
    }

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::NextAppRouter => "next-app-router",
            Self::NuxtInJavaScript => "nuxt-in-javascript",
            Self::OldLivewire => "old-livewire",
            Self::SvelteKit => "sveltekit",
            Self::Angular => "angular",
            Self::SolidStart => "solidstart",
            Self::Leptos => "leptos",
            Self::RemixAndReactRouter => "remix-and-react-router",
            Self::Astro => "astro",
            Self::ReactOnRails => "react-on-rails",
        }
    }

    fn marks(self) -> &'static [Mark] {
        match self {
            Self::OldLivewire => &[Mark::Attribute("wire:initial-data")],
            Self::NextAppRouter => &[
                Mark::ScriptCode("self.__next_f"),
                Mark::Attribute("data-next-flight"),
            ],
            Self::NuxtInJavaScript => &[
                Mark::ScriptCodeUnlessItStartsWith("window.__NUXT__", START_OF_THE_CONFIG),
                Mark::IdWith("__nuxt", "data-server-rendered"),
            ],
            Self::SvelteKit => &[
                Mark::ScriptCode("__sveltekit_"),
                Mark::Attribute("data-sveltekit-fetched"),
            ],
            Self::Angular => &[Mark::ScriptId("ng-state")],
            Self::SolidStart => &[Mark::ScriptCode("_$HY.r[")],
            Self::Leptos => &[
                Mark::ScriptCode("__RESOLVED_RESOURCES"),
                Mark::ScriptCode("__LEPTOS_RESOLVED_RESOURCES"),
                Mark::TagWith("leptos-island", "data-props"),
            ],
            Self::RemixAndReactRouter => &[
                Mark::ScriptCode("window.__remixContext"),
                Mark::ScriptCode("window.__reactRouterContext = "),
                Mark::ScriptCode("window.__reactRouterContext.streamController"),
                Mark::ScriptCode("window.__staticRouterHydrationData"),
                Mark::ScriptCode("self.__FLIGHT_DATA"),
                Mark::ScriptId("rmx-data"),
            ],
            Self::Astro => &[Mark::TagWith("astro-island", "props")],
            Self::ReactOnRails => &[
                Mark::Class("js-react-on-rails-component"),
                Mark::Attribute("data-js-react-on-rails-store"),
                Mark::ScriptId("js-react-on-rails-context"),
                Mark::ScriptCode("REACT_ON_RAILS_RSC_PAYLOADS"),
            ],
        }
    }
}

#[must_use]
pub fn find_unread_frameworks(html: &str) -> Vec<UnreadFramework> {
    let mut missing = UnreadFramework::ALL.to_vec();
    read_pieces(html, |piece| {
        missing.retain(|framework| !framework.marks().iter().any(|mark| mark.is_in(&piece)));
    });
    UnreadFramework::ALL
        .into_iter()
        .filter(|framework| !missing.contains(framework))
        .collect()
}

impl Mark {
    fn is_in(&self, piece: &Piece) -> bool {
        match piece {
            Piece::Tag(tag) => self.is_in_tag(tag),
            Piece::Script(tag, code) | Piece::CutScript(tag, code) => {
                self.is_in_tag(tag) || holds_code(tag) && self.is_in_code(code)
            }
            Piece::CutTag(tag) => self.is_in_cut_tag(tag),
        }
    }

    fn is_in_tag(&self, tag: &Tag) -> bool {
        let has_id = |id: &str| tag.attribute("id").is_some_and(|found| found == id);
        match self {
            Self::Attribute(name) => tag.attribute(name).is_some(),
            Self::TagWith(tag_name, name) => tag.is_a(tag_name) && tag.attribute(name).is_some(),
            Self::IdWith(id, name) => has_id(id) && tag.attribute(name).is_some(),
            Self::Class(class) => tag
                .attribute("class")
                .is_some_and(|classes| classes.split_whitespace().any(|one| one == *class)),
            Self::ScriptId(id) => tag.is_a(SCRIPT) && has_id(id),
            Self::ScriptCode(_) | Self::ScriptCodeUnlessItStartsWith(..) => false,
        }
    }

    fn is_in_code(&self, code: &str) -> bool {
        match self {
            Self::ScriptCode(mark) => code.contains(mark),
            Self::ScriptCodeUnlessItStartsWith(mark, start) => {
                code.contains(mark) && !code.trim_start().starts_with(start)
            }
            Self::Attribute(_)
            | Self::TagWith(..)
            | Self::IdWith(..)
            | Self::Class(_)
            | Self::ScriptId(_) => false,
        }
    }

    fn is_in_cut_tag(&self, tag: &str) -> bool {
        let has_name = |name: &str| tag.to_ascii_lowercase().contains(name);
        match self {
            Self::Attribute(name) => has_name(name),
            Self::TagWith(tag_name, _) => has_name(&format!("<{tag_name}")),
            Self::IdWith(id, name) => tag.contains(id) && has_name(name),
            Self::Class(value) | Self::ScriptId(value) => tag.contains(value),
            Self::ScriptCode(_) | Self::ScriptCodeUnlessItStartsWith(..) => false,
        }
    }
}

fn holds_code(script: &Tag) -> bool {
    script.attribute("type").is_none_or(|script_type| {
        let script_type = script_type.trim().to_ascii_lowercase();
        script_type.is_empty() || script_type == "module" || script_type.ends_with("javascript")
    })
}

#[cfg(test)]
mod tests {
    use super::UnreadFramework::{
        Angular, Astro, Leptos, NextAppRouter, NuxtInJavaScript, OldLivewire, ReactOnRails,
        RemixAndReactRouter, SolidStart, SvelteKit,
    };
    use super::*;

    const PAGES: [(UnreadFramework, &str); 30] = [
        (
            NuxtInJavaScript,
            r#"<div data-server-rendered="true" id="__nuxt"></div><script defer src="/_nuxt/static/1/a/state.js"></script>"#,
        ),
        (
            RemixAndReactRouter,
            r#"<script>window.__reactRouterContext = {"basename":"/"};</script>"#,
        ),
        (
            ReactOnRails,
            r#"<div class="js-react-on-rails-component" style="display:none" data-props="{&quot;a&quot;:1}"></div>"#,
        ),
        (
            NuxtInJavaScript,
            r#"<script type="text/javascript">window.__NUXT__={data:[]}</script>"#,
        ),
        (
            NextAppRouter,
            r#"<script type="">self.__next_f.push([1,"a"])</script>"#,
        ),
        (
            OldLivewire,
            r#"<div wire:id="a" wire:initial-data="{&quot;serverMemo&quot;:{}}">"#,
        ),
        (
            NextAppRouter,
            "<script>(self.__next_f=self.__next_f||[]).push([0])</script>",
        ),
        (
            NextAppRouter,
            r#"<script nonce="a">self.__next_f.push([1,"a"])</script>"#,
        ),
        (
            NextAppRouter,
            r#"<template data-next-flight='[1,"a"]'></template>"#,
        ),
        (
            NuxtInJavaScript,
            r#"<script>window.__NUXT__=(function(a){return {data:[a]}}("a"))</script>"#,
        ),
        (
            NuxtInJavaScript,
            r#"<script type="module">import p from "/_payload.js";window.__NUXT__={...p,...({state:{}})}</script>"#,
        ),
        (
            SvelteKit,
            r#"<script>{ __sveltekit_1a2b3c = { base: "" }; }</script>"#,
        ),
        (
            SvelteKit,
            r#"<script type="application/json" data-sveltekit-fetched data-url="/a">{"body":"{}"}</script>"#,
        ),
        (
            Angular,
            r#"<script id="ng-state" type="application/json">{}</script>"#,
        ),
        (SolidStart, r#"<script>_$HY.r["a"]={a:1}</script>"#),
        (Leptos, "<script>__RESOLVED_RESOURCES=[];</script>"),
        (
            Leptos,
            r#"<script type="module">__LEPTOS_RESOLVED_RESOURCES = new Map();</script>"#,
        ),
        (
            Leptos,
            r#"<leptos-island data-component="A" data-props='{"a":1}'></leptos-island>"#,
        ),
        (
            RemixAndReactRouter,
            r#"<script>window.__remixContext = {"state":{}};</script>"#,
        ),
        (
            RemixAndReactRouter,
            r#"<script>window.__reactRouterContext.streamController.enqueue("[]")</script>"#,
        ),
        (
            RemixAndReactRouter,
            r#"<script>window.__staticRouterHydrationData = JSON.parse("{}");</script>"#,
        ),
        (
            RemixAndReactRouter,
            r#"<script>(self.__FLIGHT_DATA||=[]).push("a")</script>"#,
        ),
        (
            RemixAndReactRouter,
            r#"<script type="application/json" id="rmx-data">{"h":{}}</script>"#,
        ),
        (
            Astro,
            r#"<astro-island uid="a" component-export="A" props="{&quot;a&quot;:[0,1]}" ssr>"#,
        ),
        (
            ReactOnRails,
            r#"<script type="application/json" class="js-react-on-rails-component" data-component-name="A">{}</script>"#,
        ),
        (
            ReactOnRails,
            r#"<script type="application/json" class="a js-react-on-rails-component b">{}</script>"#,
        ),
        (
            ReactOnRails,
            r#"<script type="application/json" data-js-react-on-rails-store="a">{}</script>"#,
        ),
        (
            ReactOnRails,
            r#"<script type="application/json" id="js-react-on-rails-context">{}</script>"#,
        ),
        (
            ReactOnRails,
            r#"<script>(self.REACT_ON_RAILS_RSC_PAYLOADS||={})["a"]||=[]</script>"#,
        ),
        (OldLivewire, "<DIV WIRE:INITIAL-DATA='{}'>"),
    ];

    #[test]
    fn each_mark_of_each_framework_is_found() {
        for (framework, page) in PAGES {
            assert_eq!(find_unread_frameworks(page), [framework], "{page}");
        }
        for framework in UnreadFramework::ALL {
            assert!(
                PAGES.iter().any(|(listed, _)| *listed == framework),
                "{framework:?}"
            );
        }
        assert_eq!(UnreadFramework::ALL.len(), 10);
    }

    #[test]
    fn each_framework_has_an_id_for_programs() {
        assert_eq!(
            UnreadFramework::ALL.map(UnreadFramework::id),
            [
                "next-app-router",
                "nuxt-in-javascript",
                "old-livewire",
                "sveltekit",
                "angular",
                "solidstart",
                "leptos",
                "remix-and-react-router",
                "astro",
                "react-on-rails",
            ]
        );
    }

    #[test]
    fn a_drawing_without_a_closing_tag_does_not_hide_the_mark() {
        for (framework, page) in PAGES {
            let page = format!("<svg><title>Loja</svg>{page}");
            assert_eq!(find_unread_frameworks(&page), [framework], "{page}");
        }
        let page = "<svg><path><script>window.__NUXT__={icon:'<svg></svg>'}</script>";
        assert_eq!(find_unread_frameworks(page), [NuxtInJavaScript]);
    }

    #[test]
    fn a_page_that_only_talks_about_a_mark_is_not_confused() {
        for (_, page) in PAGES {
            let as_text = page.replace('&', "&amp;").replace('<', "&lt;");
            let as_json = serde_json::to_string(page).unwrap().replace('<', r"\u003c");
            for talk in [
                format!("<p>{as_text}</p>"),
                format!("<!-- {page} -->"),
                format!("<textarea>{page}</textarea>"),
                format!("<title>{page}</title>"),
                format!(r#"<div title="{}"></div>"#, as_text.replace('"', "&quot;")),
                format!(r#"<script type="application/json">{as_json}</script>"#),
                format!(r#"<script type="application/ld+json">{as_json}</script>"#),
                format!(r#"<script type="text/template">{as_json}</script>"#),
            ] {
                assert_eq!(find_unread_frameworks(&talk), [], "{talk}");
            }
        }
    }

    #[test]
    fn what_is_only_similar_to_a_mark_is_not_one() {
        for page in [
            r#"<script id="app-state" type="application/json">{}</script>"#,
            r#"<div id="ng-state"></div>"#,
            r#"<script class="js-react-on-rails-component-old">{}</script>"#,
            r#"<div wire:click="a" wire:model="b" wire:id="c"></div>"#,
            r#"<div props="{}" data-props="{}"></div>"#,
            r#"<astro-island uid="a"></astro-island>"#,
            r#"<a data-sveltekit-preload-data="hover"></a>"#,
            "<script>window._$HY||(e=>{})();_$HY={events:[]}</script>",
            r#"<script src="/__sveltekit_1a2b.js"></script>"#,
            r#"<div id="__nuxt"></div>"#,
            "<script>window.__NUXT__={};window.__NUXT__.config={public:{}}</script>",
            "<script>\nwindow.__NUXT__={};window.__NUXT__.config={public:{}}</script>",
            r#"<script type="application/json" data-nuxt-data="a" id="__NUXT_DATA__">[]</script>"#,
            r#"<div data-server-rendered="true" id="app"></div>"#,
            r#"<script type="module">window.__reactRouterContext&&window.__reactRouterContext.isSpaMode</script>"#,
            "",
        ] {
            assert_eq!(find_unread_frameworks(page), [], "{page}");
        }
    }

    #[test]
    fn a_page_cut_after_the_mark_is_still_known() {
        for page in [
            r#"<script id="ng-state" type="application/json">{"props":{"a"#,
            r#"<script>self.__next_f.push([1,"a"#,
        ] {
            assert_eq!(find_unread_frameworks(page).len(), 1, "{page}");
        }
        for (page, framework) in [
            (
                r#"<div class="a" wire:initial-data="{&quot;da"#,
                OldLivewire,
            ),
            (r#"<script id="ng-state" type="applic"#, Angular),
            (
                r#"<script class="js-react-on-rails-component" da"#,
                ReactOnRails,
            ),
            (r#"<astro-island uid="a" comp"#, Astro),
            (
                r#"<div data-server-rendered="true" id="__nuxt" cl"#,
                NuxtInJavaScript,
            ),
        ] {
            assert_eq!(find_unread_frameworks(page), [framework], "{page}");
        }
        for page in [
            r#"<p>wire:initial-data</p><div class="a"#,
            r#"<script>a()</script id="ng-state"#,
        ] {
            assert_eq!(find_unread_frameworks(page), [], "{page}");
        }
    }

    #[test]
    fn a_page_can_have_more_than_one_and_each_is_said_once() {
        let page = PAGES.map(|(_, page)| format!("{page}</div>")).concat();
        assert_eq!(find_unread_frameworks(&page), UnreadFramework::ALL);
    }

    #[test]
    fn every_framework_of_the_sources_page_is_read_or_known() {
        let sources = include_str!("../../../docs/framework-sources.md");
        let mut listed: Vec<_> = sources
            .lines()
            .filter_map(|line| line.strip_prefix("| [")?.split_once("](#"))
            .map(|(name, _)| match name.split_once(", ") {
                Some((framework, part)) => format!("{framework} ({part})"),
                None => name.to_owned(),
            })
            .collect();
        let read = crate::framework::Framework::ALL.map(crate::framework::Framework::name);
        let known = UnreadFramework::ALL.map(UnreadFramework::name);
        let mut names: Vec<_> = read.into_iter().chain(known).collect();
        listed.sort_unstable();
        names.sort_unstable();
        assert_eq!(listed, names);
    }
}
