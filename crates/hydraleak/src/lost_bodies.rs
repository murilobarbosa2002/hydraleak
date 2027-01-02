use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};

use crate::har::{Origin, Response};
use crate::response::{MOST_BYTES_A_COMPRESSION_ADDS, NotRead, ResponseExamination};

const MOST_NOTES_KEPT: usize = 300_000;

#[derive(Default)]
pub struct LostBodies {
    lost: Vec<Lost>,
    sizes: HashSet<u64>,
    largest: HashMap<u64, u64>,
    keys: RandomState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Settled,
    DependsOnTheRest,
}

struct Lost {
    position: usize,
    other_side: u64,
    size: Option<i64>,
    content_length: Option<u64>,
}

impl LostBodies {
    pub fn note(&mut self, response: &Response, examination: &ResponseExamination) -> Fate {
        if self.lost.len() + self.largest.len() + self.sizes.len() >= MOST_NOTES_KEPT {
            return Fate::Settled;
        }
        if *examination == ResponseExamination::NotRead(NotRead::LostBody) {
            self.lost.push(Lost {
                position: response.position,
                other_side: self.mark_the_request(response, the_other_side(response.origin)),
                size: response.size.filter(|size| *size != 0),
                content_length: response.content_length,
            });
            return Fate::DependsOnTheRest;
        }
        let received = response.body.bytes().len();
        if received > 0 {
            let request = self.mark_the_request(response, response.origin);
            let sizes = [i64::try_from(received).ok(), response.size];
            for size in sizes.into_iter().flatten() {
                self.sizes.insert(self.keys.hash_one((request, size)));
            }
            let largest = self.largest.entry(request).or_default();
            *largest = (*largest).max(received as u64);
        }
        Fate::Settled
    }

    #[must_use]
    pub fn still_lost(self) -> Vec<usize> {
        self.lost
            .iter()
            .filter(|lost| !self.is_on_the_other_side(lost))
            .map(|lost| lost.position)
            .collect()
    }

    fn mark_the_request(&self, response: &Response, origin: Origin) -> u64 {
        let method = response.method.as_deref().unwrap_or_default();
        let url = response.url.as_deref().unwrap_or_default();
        let without_the_fragment = url.split('#').next();
        self.keys
            .hash_one((method.to_ascii_uppercase(), without_the_fragment, origin))
    }

    fn is_on_the_other_side(&self, lost: &Lost) -> bool {
        match (lost.size, self.largest.get(&lost.other_side)) {
            (_, None) => false,
            (Some(size), Some(_)) => self
                .sizes
                .contains(&self.keys.hash_one((lost.other_side, size))),
            (None, Some(largest)) => lost
                .content_length
                .is_none_or(|promised| promised <= largest + MOST_BYTES_A_COMPRESSION_ADDS),
        }
    }
}

fn the_other_side(origin: Origin) -> Origin {
    match origin {
        Origin::NotMarked => Origin::ServiceWorker,
        Origin::ServiceWorker => Origin::NotMarked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::findings::FindingsKept;
    use crate::har::Body;
    use crate::json_in_text::ClosedTexts;
    use crate::response::{NotRead, ResponseExamination};

    const A: &str = "https://loja.exemplo/1";

    fn call(url: &str, method: &str, origin: Origin, size: i64, body: Option<&str>) -> Response {
        Response {
            url: Some(url.to_owned()),
            method: Some(method.to_owned()),
            origin,
            size: Some(size),
            body: body.map_or(Body::Absent, |body| Body::Read(body.as_bytes().to_vec())),
            ..Response::default()
        }
    }

    fn clean_json<'r>() -> ResponseExamination<'r> {
        ResponseExamination::Json {
            found: Ok(Vec::new()),
            closed_texts: ClosedTexts::default(),
            findings_kept: FindingsKept::All,
        }
    }

    fn left_in(responses: Vec<Response>) -> Vec<usize> {
        let mut bodies = LostBodies::default();
        for (mut response, position) in responses.into_iter().zip(1..) {
            response.position = position;
            let examination = match response.body {
                Body::Absent => ResponseExamination::NotRead(NotRead::LostBody),
                Body::Read(_) | Body::TooLarge | Body::InvalidBase64 => clean_json(),
            };
            bodies.note(&response, &examination);
        }
        bodies.still_lost()
    }

    #[test]
    fn a_lost_body_does_not_count_if_the_other_side_of_the_service_worker_has_it() {
        let page = |size, body| call(A, "GET", Origin::ServiceWorker, size, body);
        let worker = |size, body| call(A, "GET", Origin::NotMarked, size, body);
        let body = Some("{\"a\":1}");
        for (responses, expected) in [
            (vec![page(7, None), worker(7, body)], vec![]),
            (vec![worker(7, body), page(7, None)], vec![]),
            (vec![page(7, body), worker(7, None)], vec![]),
            (vec![page(7, body), worker(0, None)], vec![]),
            (vec![page(7, None), worker(0, body)], vec![]),
            (vec![page(9, None), worker(9, body)], vec![]),
            (vec![page(7, None), page(7, None), worker(7, body)], vec![]),
            (vec![page(8, None), worker(7, body)], vec![1]),
            (vec![page(7, None), worker(7, None)], vec![1, 2]),
            (vec![worker(7, None), worker(7, body)], vec![1]),
            (vec![page(7, None), page(7, body)], vec![1]),
            (vec![page(0, None), page(7, body)], vec![1]),
            (vec![page(7, None), worker(7, Some(""))], vec![1]),
            (vec![page(7, None)], vec![1]),
            (vec![], vec![]),
        ] {
            let shown = format!("{responses:?}");
            assert_eq!(left_in(responses), expected, "{shown}");
        }
    }

    #[test]
    fn a_body_that_cannot_be_the_promised_one_does_not_count_as_found() {
        for (promised, expected) in [
            (None, vec![]),
            (Some(7), vec![]),
            (Some(7 + 32), vec![]),
            (Some(7 + 33), vec![1]),
        ] {
            let mut lost = call(A, "POST", Origin::NotMarked, 0, None);
            lost.content_length = promised;
            let small = call(A, "POST", Origin::ServiceWorker, 7, Some("{\"a\":1}"));
            let smaller = call(A, "POST", Origin::ServiceWorker, 2, Some("{}"));
            let left = left_in(vec![lost, small, smaller]);
            assert_eq!(left, expected, "{promised:?}");
        }
    }

    #[test]
    fn a_huge_file_does_not_keep_every_response_and_what_is_not_kept_stays_lost() {
        let lost = call(A, "GET", Origin::ServiceWorker, 7, None);
        let examination = ResponseExamination::NotRead(NotRead::LostBody);
        let mut bodies = LostBodies::default();
        for size in 0..100_000 {
            let mut found = call(A, "GET", Origin::NotMarked, size + 100, Some("{}"));
            found.position = 1;
            bodies.note(&found, &clean_json());
        }
        for _ in 0..199_998 {
            let fate = bodies.note(&lost, &examination);
            assert_eq!(fate, Fate::DependsOnTheRest);
        }
        assert_eq!(bodies.note(&lost, &examination), Fate::Settled);
        assert_eq!(bodies.still_lost().len(), 199_998);
    }

    #[test]
    fn the_other_side_has_the_same_method_and_address() {
        let lost = || {
            call(
                "https://loja.exemplo/1#a",
                "GET",
                Origin::ServiceWorker,
                7,
                None,
            )
        };
        for (url, method, expected) in [
            (A, "GET", vec![]),
            ("https://loja.exemplo/1#b", "get", vec![]),
            (A, "POST", vec![1]),
            ("https://loja.exemplo/1?a", "GET", vec![1]),
            ("https://loja.exemplo/2", "GET", vec![1]),
        ] {
            let other = call(url, method, Origin::NotMarked, 7, Some("{\"a\":1}"));
            assert_eq!(left_in(vec![lost(), other]), expected, "{method} {url}");
        }
    }
}
