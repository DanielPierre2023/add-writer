//! HTML import and export via `craft-html`.

use add_writer_doc::{Document, SectionProps};

pub use craft_html::doc::{ImageLoader, PAGE_FONT, css_len_pt, decode, decode_as, decode_entity, esc, export_flow, parse, parse_with, unescape};

fn shared_section(page: &SectionProps) -> craft_wordmodel::SectionProps {
    let mut d = Document::new();
    d.last_section = page.clone();
    add_writer_docx::to_shared_model(&d).map(|s| s.last_section).unwrap_or_default()
}

pub fn import(html: &str) -> Document {
    add_writer_docx::from_shared_model(craft_html::doc::import(html)).unwrap_or_default()
}

pub fn import_page(html: &str, images: ImageLoader<'_>) -> Document {
    add_writer_docx::from_shared_model(craft_html::doc::import_page(html, images)).unwrap_or_default()
}

pub fn import_with(html: &str, images: ImageLoader<'_>) -> Document {
    add_writer_docx::from_shared_model(craft_html::doc::import_with(html, images)).unwrap_or_default()
}

pub fn import_on(html: &str, images: ImageLoader<'_>, page: &SectionProps) -> Document {
    add_writer_docx::from_shared_model(craft_html::doc::import_on(html, images, &shared_section(page))).unwrap_or_default()
}

pub fn export(doc: &Document) -> String {
    match add_writer_docx::to_shared_model(doc) {
        // craft-html's generator meta names WordCraft; this fork writes its own name.
        Ok(shared) => craft_html::doc::export(&shared).replacen(
            "<meta name=\"generator\" content=\"WordCraft\">",
            "<meta name=\"generator\" content=\"ADD Writer\">",
            1,
        ),
        Err(_) => String::new(),
    }
}

pub fn export_fragment(doc: &Document) -> String {
    match add_writer_docx::to_shared_model(doc) {
        Ok(shared) => craft_html::doc::export_fragment(&shared),
        Err(_) => String::new(),
    }
}
