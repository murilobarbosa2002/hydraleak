use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use hydraleak::extraction::Extraction;
use hydraleak::framework::Framework;

fn folder_of(framework: Framework) -> &'static str {
    match framework {
        Framework::Inertia => "inertia",
    }
}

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
    let mut known = Framework::ALL.map(folder_of);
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
                    folder_of(framework) == folder,
                    "{folder}/{name} com {framework:?}"
                );
            }
        }
    }
}
