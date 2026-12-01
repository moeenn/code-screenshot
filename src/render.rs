mod colors;
mod helpers;
mod shadow;

use crate::config;
use svg::Document;
use svg::node::element::{Rectangle, Text};

pub fn render_document(content: &str) -> Document {
    let line_count = content.split("\n").count() as i8;
    let titlebar_height = config::TITLE_FONT_SIZE + (2.0 * config::TITLE_PADDING);
    let body_height =
        (2.0 * config::BODY_PADDING) + (line_count as f32 * config::CONTENT_LINE_HEIGHT);
    let window_height = titlebar_height + body_height;
    let full_height = window_height + (2.0 * config::OUTER_PADDING);

    let background = Rectangle::new()
        .set("fill", config::OUTER_BG)
        .set("x", 0)
        .set("y", 0)
        .set("width", config::WIDTH)
        .set("height", full_height);

    let titlebar = Rectangle::new()
        .set("fill", config::TITLE_BG)
        .set("x", config::OUTER_PADDING)
        .set("y", config::OUTER_PADDING)
        .set("width", config::WIDTH - (2.0 * config::OUTER_PADDING))
        .set("height", titlebar_height)
        .set("stroke", config::TITLE_BORDER)
        .set("stroke-width", config::BORDER_WIDTH)
        .set("rx", config::BORDER_RADIUS)
        .set("ry", config::BORDER_RADIUS);

    let title = Text::new("main.go")
        .set("x", config::OUTER_PADDING + config::TITLE_PADDING)
        .set(
            "y",
            config::OUTER_PADDING + config::TITLE_FONT_SIZE + config::TITLE_PADDING,
        )
        .set("font-family", config::FONT_FAMILY)
        .set("font-weight", "medium")
        .set("font-size", config::TITLE_FONT_SIZE)
        .set("fill", config::TITLE_FG);

    let body = Rectangle::new()
        .set("fill", colors::CODE_BG)
        .set("stroke", config::TITLE_BORDER)
        .set("stroke-width", config::BORDER_WIDTH)
        .set("rx", config::BORDER_RADIUS)
        .set("ry", config::BORDER_RADIUS)
        .set("x", config::OUTER_PADDING)
        .set("y", config::OUTER_PADDING)
        .set("width", config::WIDTH - (2.0 * config::OUTER_PADDING))
        .set("height", window_height)
        .set("filter", "url(#shadow)");

    let ln_container = Rectangle::new()
        .set("fill", colors::LN_BG)
        .set("stroke", config::TITLE_BORDER)
        .set("stroke-width", config::BORDER_WIDTH)
        .set("x", config::OUTER_PADDING)
        .set("y", config::OUTER_PADDING + titlebar_height)
        .set("width", config::LN_WIDTH)
        .set("height", body_height);

    // let defs = shadow::render_shadow();
    let mut document = Document::new()
        .set("viewBox", (0, 0, config::WIDTH, full_height))
        // .add(defs)
        .add(background)
        .add(body)
        .add(titlebar)
        .add(title)
        .add(ln_container);

    // add line numbers.
    let mut y = config::OUTER_PADDING + titlebar_height + config::BODY_PADDING + config::FONT_SIZE;
    for i in 1..=line_count {
        let line_n = Text::new(i.to_string())
            .set("font-family", config::FONT_FAMILY)
            .set("font-size", config::TITLE_FONT_SIZE)
            .set("text-anchor", "end")
            .set("fill", colors::LN_FG)
            .set(
                "x",
                config::OUTER_PADDING + (2.0 * config::LN_PADDING) + 0.8,
            )
            .set("y", y)
            .set("width", config::LN_WIDTH - (2.0 * config::LN_PADDING));

        document = document.add(line_n);
        y += config::CONTENT_LINE_HEIGHT;
    }

    let mut y = config::OUTER_PADDING + titlebar_height + config::BODY_PADDING + config::FONT_SIZE;
    for line in content.split("\n") {
        let indentation_level = helpers::count_leading_tabs(line);
        let x = config::LN_WIDTH
            + config::OUTER_PADDING
            + config::BODY_PADDING
            + (indentation_level as f32 * config::TAB_WIDTH);
        let content = Text::new(line)
            .set("font-family", config::FONT_FAMILY)
            .set("font-size", config::FONT_SIZE)
            .set("fill", colors::CODE_FG)
            .set("x", x)
            .set("y", y)
            .set("width", config::WIDTH - (2.0 * config::BODY_PADDING));

        document = document.add(content);
        y += config::CONTENT_LINE_HEIGHT;
    }

    document
}
