use std::borrow::Cow;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::convert::Infallible;

use html5gum::emitters::callback::{CallbackEmitter, CallbackEvent};
use html5gum::{
    DefaultEmitter, Emitter, Error, ForwardingEmitter, Span, StartTag, State, Token, Tokenizer,
    naive_next_state,
};

pub const SCRIPT: &str = "script";
const DRAWINGS: &[&str] = &["svg", "math"];

pub struct Tag<'h> {
    start: StartTag<usize>,
    text: &'h str,
}

pub enum Piece<'h> {
    Tag(Tag<'h>),
    Script(Tag<'h>, String),
    CutScript(Tag<'h>, String),
    CutTag(&'h str),
}

impl Tag<'_> {
    pub fn is_a(&self, name: &str) -> bool {
        *self.start.name == *name.as_bytes()
    }

    pub fn attribute(&self, name: &str) -> Option<Cow<'_, str>> {
        let value = self.start.attributes.get(name.as_bytes())?;
        Some(String::from_utf8_lossy(value))
    }

    pub fn values_of(&self, name: &str) -> Vec<String> {
        let mut values: Vec<String> = Vec::new();
        if self.attribute(name).is_none() {
            return values;
        }
        let mut is_the_name = false;
        let emitter = CallbackEmitter::new(|event: CallbackEvent<'_>, _: Span<()>| {
            if let CallbackEvent::AttributeName { name: found } = event {
                is_the_name = *found == *name.as_bytes();
                if is_the_name {
                    values.push(String::new());
                }
            } else if let CallbackEvent::AttributeValue { value } = event {
                if let Some(last) = values.last_mut().filter(|_| is_the_name) {
                    last.push_str(&String::from_utf8_lossy(value));
                }
            }
            None::<Infallible>
        });
        let Ok(()) = Tokenizer::new_with_emitter(self.text, emitter).finish();
        values
    }
}

struct EmitterWithDrawings<'d> {
    emitter: DefaultEmitter<usize>,
    open_drawings: &'d Cell<usize>,
}

impl ForwardingEmitter for EmitterWithDrawings<'_> {
    type Token = Token<usize>;

    fn inner(&mut self) -> &mut impl Emitter<Token = Self::Token> {
        &mut self.emitter
    }

    fn adjusted_current_node_present_but_not_in_html_namespace(&mut self) -> bool {
        self.open_drawings.get() > 0
    }
}

struct ClosingTags<'h> {
    html: &'h str,
    next: BTreeMap<Vec<u8>, Option<usize>>,
}

impl ClosingTags<'_> {
    fn is_the_next_of(&mut self, tag_name: &[u8], start: usize) -> bool {
        let of_a_drawing = DRAWINGS
            .iter()
            .filter_map(|drawing| self.find(drawing.as_bytes(), start))
            .min();
        self.find(tag_name, start)
            .is_some_and(|of_the_tag| of_a_drawing.is_none_or(|drawing| of_the_tag < drawing))
    }

    fn find(&mut self, tag_name: &[u8], start: usize) -> Option<usize> {
        let known = self.next.get(tag_name).copied().unwrap_or(Some(0));
        if known.is_none_or(|position| position >= start) {
            return known;
        }
        let next = find_closing_tag(self.html, start, tag_name);
        self.next.insert(tag_name.to_vec(), next);
        next
    }
}

#[must_use]
pub fn find_closing_tag(html: &str, start: usize, tag_name: &[u8]) -> Option<usize> {
    let bytes = html.as_bytes();
    html.get(start..)
        .unwrap_or_default()
        .match_indices("</")
        .map(|(position, _)| start + position)
        .find(|position| closes(&bytes[position + "</".len()..], tag_name))
}

fn closes(tag: &[u8], tag_name: &[u8]) -> bool {
    tag.split_at_checked(tag_name.len())
        .is_some_and(|(name, rest)| {
            name.eq_ignore_ascii_case(tag_name)
                && rest
                    .first()
                    .is_some_and(|byte| byte.is_ascii_whitespace() || b"/>".contains(byte))
        })
}

pub fn read_pieces<'h>(html: &'h str, mut see: impl FnMut(Piece<'h>)) {
    let mut open_script: Option<(Tag, String)> = None;
    let open_drawings = Cell::new(0_usize);
    let mut closing_tags = ClosingTags {
        html,
        next: BTreeMap::new(),
    };
    let mut is_cut_inside_a_tag = false;
    let mut end_of_last_token = 0;
    let mut emitter = DefaultEmitter::<usize>::new_with_span();
    emitter.naively_switch_states(true);
    let emitter = EmitterWithDrawings {
        emitter,
        open_drawings: &open_drawings,
    };
    let mut tokenizer = Tokenizer::new_with_emitter(html, emitter);
    while let Some(Ok(token)) = tokenizer.next() {
        end_of_last_token = match token {
            Token::StartTag(tag) => {
                let end = tag.span.end;
                let is_markup_inside = open_drawings.get() > 0
                    && naive_next_state(&tag.name).is_some()
                    && (tag.self_closing || !closing_tags.is_the_next_of(&tag.name, end));
                if is_markup_inside {
                    tokenizer.set_state(State::Data);
                }
                if is_drawing(&tag.name) && !tag.self_closing {
                    open_drawings.set(open_drawings.get() + 1);
                }
                let is_closed = is_markup_inside && tag.self_closing;
                let tag = Tag {
                    text: html.get(tag.span.start..end).unwrap_or_default(),
                    start: tag,
                };
                if tag.is_a(SCRIPT) && !is_closed {
                    open_script = Some((tag, String::new()));
                } else {
                    see(Piece::Tag(tag));
                }
                end
            }
            Token::EndTag(tag) => {
                if let Some((script, code)) = open_script.take() {
                    see(Piece::Script(script, code));
                }
                if is_drawing(&tag.name) {
                    open_drawings.set(open_drawings.get().saturating_sub(1));
                }
                tag.span.end
            }
            Token::String(text) => {
                if let Some((_, code)) = &mut open_script {
                    code.push_str(&String::from_utf8_lossy(&text));
                }
                text.span.end
            }
            Token::Error(error) => {
                is_cut_inside_a_tag |= error.value == Error::EofInTag;
                end_of_last_token
            }
            Token::Comment(comment) => comment.span.end,
            Token::Doctype(doctype) => doctype.span.end,
            Token::ProcessingInstruction(instruction) => instruction.span.end,
        };
    }
    if let Some((script, code)) = open_script {
        see(Piece::CutScript(script, code));
    } else if is_cut_inside_a_tag {
        see(Piece::CutTag(html.get(end_of_last_token..).unwrap_or(html)));
    }
}

fn is_drawing(tag_name: &[u8]) -> bool {
    DRAWINGS.iter().any(|name| *tag_name == *name.as_bytes())
}

pub fn starts_as_a_page(text: &str) -> bool {
    let mut rest = text.trim_start();
    while let Some(after) = skip_what_comes_before_a_page(rest) {
        rest = after.trim_start();
    }
    ["<!doctype html", "<html"].iter().any(|start| {
        rest.get(..start.len())
            .is_some_and(|written| written.eq_ignore_ascii_case(start))
    })
}

fn skip_what_comes_before_a_page(text: &str) -> Option<&str> {
    let (inside, end) = match text.strip_prefix("<!--") {
        Some(comment) => (comment, "-->"),
        None => (text.strip_prefix("<?")?, ">"),
    };
    inside.split_once(end).map(|(_, after)| after)
}
