use super::model::*;
use super::store;
use base64::{engine::general_purpose::STANDARD, Engine};
pub fn markdown(s: &str) -> Doc {
    use pulldown_cmark::{html::push_html, Options, Parser};
    let mut out = String::new();
    push_html(
        &mut out,
        Parser::new_ext(
            s,
            Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS,
        ),
    );
    html(&out)
}
fn url(s: &str) -> bool {
    (s.starts_with("https://") || s.starts_with("http://")) && !s.contains(['\n', '\r', ' '])
}
pub fn html(input: &str) -> Doc {
    fn visit(
        n: ego_tree::NodeRef<scraper::Node>,
        mut style: Style,
        b: &mut Block,
        out: &mut Vec<Atom>,
        depth: usize,
    ) {
        if depth > 100 {
            return;
        }
        if let Some(x) = n.value().as_text() {
            if x.trim().is_empty() && x.contains('\n') {
                return;
            }
            let x = if n
                .prev_sibling()
                .and_then(|s| s.value().as_element())
                .is_some_and(|e| e.name() == "input")
            {
                x.trim_start_matches('\n')
            } else {
                x.as_ref()
            };
            out.extend(atoms(x, &style, b));
            return;
        }
        let mut block = false;
        let mut simple = false;
        if let Some(e) = n.value().as_element() {
            let name = e.name();
            block = matches!(
                name,
                "p" | "h1" | "h2" | "h3" | "h4" | "li" | "tr" | "hr" | "pre" | "div"
            );
            if block && out.last().is_some_and(|a| a.end.is_none()) {
                out.extend(atoms("\n", &style, b))
            }
            if block {
                *b = Block::default()
            }
            match name {
                "script" | "style" | "head" | "template" | "iframe" | "noscript" => return,
                "br" => {
                    out.extend(atoms("\n", &style, b));
                    return;
                }
                "b" | "strong" => style.bold = true,
                "em" | "i" => style.italic = true,
                "s" | "del" | "strike" => style.strike = true,
                "u" => style.underline = true,
                "code" | "pre" => style.font = 2,
                "a" => {
                    if let Some(x) = e.attr("href").filter(|s| url(s)) {
                        style.link = x.into()
                    }
                }
                "h1" => b.kind = 1,
                "h2" => b.kind = 2,
                "h3" | "h4" => b.kind = 3,
                "li" => {
                    b.kind = if n
                        .parent()
                        .and_then(|p| p.value().as_element())
                        .is_some_and(|e| e.name() == "ol")
                    {
                        5
                    } else {
                        4
                    }
                }
                "input" if e.attr("type") == Some("checkbox") => {
                    b.kind = if e.attr("checked").is_some() { 7 } else { 6 }
                }
                "hr" => b.kind = 8,
                "tr" => b.kind = 9,
                "td" | "th" => {
                    if n.prev_siblings().any(|s| s.value().is_element()) {
                        out.extend(atoms("\t", &style, b))
                    }
                }
                "img" => {
                    let key = e
                        .attr("data-id")
                        .or_else(|| {
                            e.attr("src")
                                .and_then(|x| x.strip_prefix("images/")?.strip_suffix(".png"))
                        })
                        .unwrap_or_default();
                    if !key.is_empty() && key.bytes().all(|x| x.is_ascii_alphanumeric()) {
                        b.image = key.into()
                    } else {
                        out.extend(atoms(e.attr("alt").unwrap_or("[Image]"), &style, b))
                    }
                }
                _ => {}
            }
            if let Some(x) = e
                .attr("data-block")
                .and_then(|s| serde_json::from_str::<Block>(s).ok())
                .filter(|x| {
                    x.kind < 10
                        && x.image_width <= 100
                        && x.image_align < 3
                        && x.indent <= 8
                        && x.gap <= 4
                        && x.align < 3
                        && x.image.bytes().all(|c| c.is_ascii_alphanumeric())
                })
            {
                *b = x;
                simple = true
            }
            if let Some(x) = e
                .attr("data-style")
                .and_then(|s| serde_json::from_str::<Style>(s).ok())
                .filter(|x| {
                    (x.color as usize) < HEX.len()
                        && (x.highlight as usize) < MARK_HEX.len()
                        && x.font < 3
                        && (8..=72).contains(&x.size)
                })
            {
                style = x
            }
            if e.attr("data-decoration").is_some() {
                return;
            }
        }
        let start = out.len();
        for child in n.children() {
            visit(child, style.clone(), b, out, depth + 1)
        }
        if block && (simple || out.len() == start || out.last().is_some_and(|a| a.end.is_none())) {
            out.extend(atoms("\n", &Style::default(), b));
            *b = Block::default()
        }
    }
    let h = scraper::Html::parse_fragment(input);
    let mut out = vec![];
    let mut b = Block::default();
    visit(h.tree.root(), Style::default(), &mut b, &mut out, 0);
    if out.last().is_none_or(|a| a.end.is_none()) {
        out.extend(atoms("\n", &Style::default(), &b))
    }
    Doc(out)
}
fn esc(x: &str) -> String {
    x.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
pub fn export(doc: &Doc, ext: &str) -> String {
    export_from(doc, ext, &store::dir()).0
}
pub fn export_from(doc: &Doc, ext: &str, dir: &std::path::Path) -> (String, usize) {
    let mut missing = 0;
    if ext == "txt" {
        return (doc.text(), 0);
    }
    let html = ext == "html";
    let mut out = Vec::new();
    let mut table = false;
    let mut count = Numbering::default();
    for (row, b) in doc.rows() {
        let number = count.prefix(b);
        let prefix = match b.kind {
            1 => "# ".into(),
            2 => "## ".into(),
            3 => "### ".into(),
            4 => "- ".into(),
            5 if !html => format!(
                "{}{}. ",
                "    ".repeat(b.indent as usize),
                number
                    .trim_end_matches([' ', '.'])
                    .rsplit('.')
                    .next()
                    .unwrap_or("1")
            ),
            5 => number,
            6 => "- [ ] ".into(),
            7 => "- [x] ".into(),
            8 => "---".into(),
            9 => "| ".into(),
            _ => String::new(),
        };
        let mut line = String::new();
        if html {
            let size = [17, 30, 25, 21].get(b.kind as usize).copied().unwrap_or(17);
            let align = ["left", "center", "right"][b.align as usize];
            line+=&format!("<p data-block=\"{}\" style=\"white-space:pre-wrap;text-align:{align};margin-left:{}px;margin-bottom:{}px;font-size:{size}px;min-height:1em\">",esc(&serde_json::to_string(b).unwrap()),b.indent*20,6+b.gap*5);
            if b.kind >= 4 && b.kind != 9 {
                line += &format!("<span data-decoration=\"true\">{prefix}</span>")
            }
            if !b.image.is_empty() {
                if let Ok(bytes) = crate::data::bounded(&store::imgpath(dir, &b.image), 25 << 20)
                    .and_then(|bytes| {
                        store::decode_image(&bytes).map_err(std::io::Error::other)?;
                        Ok(bytes)
                    })
                {
                    let width = if b.image_width == 0 {
                        "auto".into()
                    } else {
                        format!("{}%", b.image_width)
                    };
                    let margin = ["0 auto 0 0", "0 auto", "0 0 0 auto"][b.image_align as usize];
                    line+=&format!("<img data-id=\"{}\" style=\"display:block;max-width:100%;width:{width};margin:{margin}\" src=\"data:image/png;base64,{}\">",b.image,STANDARD.encode(bytes))
                } else {
                    missing += 1;
                }
            }
        } else {
            if !b.image.is_empty() {
                line += &format!("![Image](images/{}.png)\n", b.image)
            }
            line += &"  ".repeat(b.indent as usize);
            line += &prefix
        }
        let mut i = 0;
        while i < row.len() {
            let s = &row[i].style;
            let mut j = i + 1;
            while j < row.len() && row[j].style == *s {
                j += 1
            }
            let mut x = string(&row[i..j]);
            i = j;
            if html {
                let family = ["sans-serif", "serif", "monospace"][s.font as usize];
                let size = if matches!(b.kind, 1..=3) {
                    format!("{}em", s.size as f32 / 17.)
                } else {
                    format!("{}px", s.size)
                };
                let bg = if s.highlight == 0 {
                    String::new()
                } else {
                    format!("background-color:#{:06x};", MARK_HEX[s.highlight as usize])
                };
                x=format!("<span data-style=\"{}\" style=\"{bg}color:#{:06x};font-family:{family};font-size:{size};font-weight:{};font-style:{};text-decoration:{} {}\">{}</span>",esc(&serde_json::to_string(s.as_ref()).unwrap()),HEX[s.color as usize],if s.bold||matches!(b.kind,1..=3){"bold"}else{"normal"},if s.italic{"italic"}else{"normal"},if s.underline{"underline"}else{""},if s.strike{"line-through"}else{""},esc(&x));
                if url(&s.link) {
                    x = format!("<a href=\"{}\">{x}</a>", esc(&s.link))
                }
            } else {
                x = x
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('*', "\\*")
                    .replace('_', "\\_");
                if b.kind == 9 {
                    x = x.replace('\t', " | ")
                }
                if s.bold {
                    x = format!("**{x}**")
                }
                if s.italic {
                    x = format!("*{x}*")
                }
                if s.strike {
                    x = format!("~~{x}~~")
                }
                if s.underline {
                    x = format!("<u>{x}</u>")
                }
                if url(&s.link) {
                    x = format!("[{x}]({})", s.link)
                }
            }
            line += &x
        }
        if html {
            line += "</p>"
        } else if b.kind == 9 {
            line += " |";
            if !table {
                line += &format!(
                    "\n|{}",
                    " --- |".repeat(1 + row.iter().filter(|a| a.s == "\t").count())
                )
            }
        } else if !matches!(b.kind, 4..=7) && !line.is_empty() {
            line.push('\n')
        }
        table = b.kind == 9;
        out.push(line)
    }
    let output = if html {
        format!("<!doctype html><meta charset=\"utf-8\"><body style=\"background:#121510;color:#ebe4d1\">{}</body>",out.join("\n"))
    } else {
        out.join("\n")
    };
    (output, missing)
}
