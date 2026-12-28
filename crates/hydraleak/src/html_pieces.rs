use std::borrow::Cow;

use html5gum::{DefaultEmitter, Error, StartTag, State, Token, Tokenizer};

pub const SCRIPT: &str = "script";
const DRAWINGS: [&[u8]; 2] = [b"svg", b"math"];

pub struct Tag(StartTag<usize>);

pub enum Piece<'h> {
    Tag(Tag),
    Script(Tag, String),
    CutScript(Tag, String),
    CutTag(&'h str),
}

impl Tag {
    pub fn is_a(&self, name: &str) -> bool {
        *self.0.name == *name.as_bytes()
    }

    pub fn attribute(&self, name: &str) -> Option<Cow<'_, str>> {
        let value = self.0.attributes.get(name.as_bytes())?;
        Some(String::from_utf8_lossy(value))
    }
}

pub fn read_pieces<'h>(html: &'h str, mut see: impl FnMut(Piece<'h>)) {
    let mut open_script: Option<(Tag, String)> = None;
    let mut open_drawings = 0_usize;
    let mut is_cut_inside_a_tag = false;
    let mut end_of_last_token = 0;
    let mut emitter = DefaultEmitter::<usize>::new_with_span();
    emitter.naively_switch_states(true);
    let mut tokenizer = Tokenizer::new_with_emitter(html, emitter);
    while let Some(Ok(token)) = tokenizer.next() {
        end_of_last_token = match token {
            Token::StartTag(tag) => {
                let end = tag.span.end;
                let is_closed = tag.self_closing && open_drawings > 0;
                if is_closed {
                    tokenizer.set_state(State::Data);
                }
                if is_drawing(&tag.name) && !tag.self_closing {
                    open_drawings += 1;
                }
                if *tag.name == *SCRIPT.as_bytes() && !is_closed {
                    open_script = Some((Tag(tag), String::new()));
                } else {
                    see(Piece::Tag(Tag(tag)));
                }
                end
            }
            Token::EndTag(tag) => {
                if let Some((script, code)) = open_script.take() {
                    see(Piece::Script(script, code));
                }
                if is_drawing(&tag.name) {
                    open_drawings = open_drawings.saturating_sub(1);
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
    DRAWINGS.contains(&tag_name)
}
