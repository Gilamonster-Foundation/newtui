//! Scrybe renders the passive document. For explicit loading use the
//! same Markdown parser with source offsets, before the AST drops them.
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

#[derive(Debug)]
pub(super) struct Block {
    pub info: String,
    pub text: String,
    pub line: usize,
    pub heading: Option<usize>,
}

pub(super) fn blocks(source: &str) -> Result<Vec<Block>, String> {
    let mut starts = vec![0];
    starts.extend(source.match_indices('\n').map(|(i, _)| i + 1));
    let line = |offset| starts.partition_point(|&start| start <= offset);
    let mut depth = 0;
    let mut heading = None;
    let mut current: Option<Block> = None;
    let mut blocks = Vec::new();
    let opts = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_TASKLISTS;
    for (event, span) in Parser::new_ext(source, opts).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    match tag {
                        Tag::Heading { level, .. } => {
                            heading = (level == HeadingLevel::H2).then(|| line(span.start));
                        }
                        Tag::CodeBlock(CodeBlockKind::Fenced(info)) => {
                            current = Some(Block {
                                info: info.trim().into(),
                                text: String::new(),
                                line: line(span.start),
                                heading,
                            });
                        }
                        _ => {}
                    }
                }
                depth += 1;
            }
            Event::Text(text) => {
                if let Some(block) = &mut current {
                    block.text.push_str(&text);
                }
            }
            Event::End(end) => {
                depth -= 1;
                if end != TagEnd::CodeBlock || depth != 0 {
                    continue;
                }
                let Some(block) = current.take() else {
                    continue;
                };
                let opted_in = block.info == "mermaid"
                    && block.text.lines().next().map(str::trim) == Some("%% newtui");
                let marker = block.info.split_whitespace().next().unwrap_or_default();
                if !opted_in && marker != "newtui" && !marker.starts_with("newtui-") {
                    continue;
                }
                // CommonMark permits a fence to continue to EOF. Running an
                // unfinished example should instead give the author a line.
                let raw = &source[span];
                let mut lines = raw.lines();
                let opening = lines.next().unwrap_or_default().trim_start();
                let marker = opening.chars().next().unwrap_or(' ');
                let length = opening.chars().take_while(|&c| c == marker).count();
                let last = lines.next_back().unwrap_or_default().trim();
                if length < 3 || last.len() < length || !last.chars().all(|c| c == marker) {
                    return Err(format!("line {} unclosed layout fence", block.line));
                }
                blocks.push(block);
            }
            _ => {}
        }
    }
    Ok(blocks)
}
