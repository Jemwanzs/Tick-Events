//! One text, sent both plain and as HTML, so the two never say different things.

use tickevents_email::{Address, Message};

// Email programs know neither our stylesheet nor its variables. A test keeps these
// equal to the light tokens in tokens.css.
const BACKGROUND: &str = "#fffaf3";
const SURFACE: &str = "#ffffff";
const TEXT: &str = "#101014";
const MUTED: &str = "#5c5664";
const ACTION: &str = "#b60070";
const ON_ACTION: &str = "#ffffff";
const HEADER: &str = "#101014";
const ON_HEADER: &str = "#fffaf3";

const FOOTER: &str = "This message is about your Tick'Events account.";

pub struct Letter {
    subject: &'static str,
    parts: Vec<Part>,
    footer: &'static str,
}

enum Part {
    Text(String),
    /// A button, with the address written out below it for who cannot use one.
    Button {
        label: &'static str,
        address: String,
    },
}

impl Letter {
    pub fn new(subject: &'static str) -> Self {
        Self {
            subject,
            parts: Vec::new(),
            footer: FOOTER,
        }
    }

    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Text(text.into()));
        self
    }

    #[must_use]
    pub fn button(mut self, label: &'static str, address: String) -> Self {
        self.parts.push(Part::Button { label, address });
        self
    }

    /// Why the person gets this, when it is not about their account.
    #[must_use]
    pub fn footer(mut self, footer: &'static str) -> Self {
        self.footer = footer;
        self
    }

    pub fn to(&self, to: Address) -> Message {
        Message {
            to,
            subject: self.subject.to_owned(),
            text: self.plain(),
            html: self.html(),
        }
    }

    fn plain(&self) -> String {
        let parts = self.parts.iter().map(|part| match part {
            Part::Text(text) => text.clone(),
            Part::Button { label, address } => format!("{label}:\n{address}"),
        });
        let parts: Vec<_> = parts.chain([self.footer.to_owned()]).collect();
        parts.join("\n\n")
    }

    /// Tables and inline styles, because many email programs know nothing newer.
    /// Nothing is loaded from elsewhere: pictures are often blocked, and loading one
    /// would tell that the message was opened.
    fn html(&self) -> String {
        let subject = escape(self.subject);
        let body: String = self
            .parts
            .iter()
            .map(|part| match part {
                Part::Text(text) => {
                    format!(r#"<p style="margin:0 0 16px">{}</p>"#, escape(text))
                }
                Part::Button { label, address } => {
                    let (label, address) = (escape(label), escape(address));
                    format!(
                        r#"<p style="margin:0 0 16px"><a href="{address}" style="display:inline-block;padding:12px 24px;border-radius:8px;background:{ACTION};color:{ON_ACTION};font-weight:600;text-decoration:none">{label}</a></p><p style="margin:0 0 16px;font-size:14px;color:{MUTED};word-break:break-all">Or copy this address into your browser:<br>{address}</p>"#
                    )
                }
            })
            .collect();
        let footer = escape(self.footer);
        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width"><meta name="color-scheme" content="light"><title>{subject}</title></head>
<body style="margin:0;background:{BACKGROUND};color:{TEXT};font-family:Outfit,'Segoe UI',Helvetica,Arial,sans-serif;font-size:16px;line-height:1.5">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0"><tr><td align="center" style="padding:24px 12px">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="max-width:560px;background:{SURFACE};text-align:left">
<tr><td style="padding:20px 24px;background:{HEADER};color:{ON_HEADER};font-size:18px;font-weight:600">Tick&#39;Events</td></tr>
<tr><td style="padding:24px"><h1 style="margin:0 0 16px;font-size:22px;line-height:1.3">{subject}</h1>{body}</td></tr>
<tr><td style="padding:0 24px 24px;font-size:14px;color:{MUTED}">{footer}</td></tr>
</table></td></tr></table>
</body>
</html>
"#
        )
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_forms_say_the_same_and_nothing_becomes_markup() {
        let message = Letter::new("Hello & welcome")
            .text("A <b> \"name\"")
            .button("Open", "https://example.test/a?b=1&c=2#d".to_owned())
            .to("ana@example.test".parse().unwrap());
        assert_eq!(
            message.text,
            format!("A <b> \"name\"\n\nOpen:\nhttps://example.test/a?b=1&c=2#d\n\n{FOOTER}")
        );
        for expected in [
            "<title>Hello &amp; welcome</title>",
            "A &lt;b&gt; &quot;name&quot;",
            r#"href="https://example.test/a?b=1&amp;c=2#d""#,
        ] {
            assert!(message.html.contains(expected), "{expected}");
        }
        for loaded in ["<img", "url(", "<link", "<script"] {
            assert!(!message.html.contains(loaded), "{loaded}");
        }
    }

    #[test]
    fn the_colours_are_the_design_tokens() {
        let css = include_str!("../../../../apps/web/src/styles/tokens.css").to_lowercase();
        for (token, colour) in [
            ("--color-bg", BACKGROUND),
            ("--color-surface", SURFACE),
            ("--color-text", TEXT),
            ("--color-text-muted", MUTED),
            ("--color-action-bg", ACTION),
            ("--color-action-text", ON_ACTION),
            ("--brand-midnight", HEADER),
            ("--brand-ivory", ON_HEADER),
        ] {
            let (_, rest) = css.split_once(&format!("{token}:")).expect(token);
            let (value, _) = rest.split_once(';').unwrap();
            let light = value.trim().trim_start_matches("light-dark(");
            let light = light.split(',').next().unwrap();
            assert_eq!(light, colour, "{token}");
        }
    }
}
