use svg::node::element::{Definitions, Element, Rectangle, Text};
use svg::{Document, Node};

const WIDTH: f32 = 160.0;
const FONT_FAMILY: &str = "Cascadia Code";
const FONT_SIZE: f32 = 3.0;
const TITLE_FONT_SIZE: f32 = 2.2;
const OUTER_PADDING: f32 = 5.0;

const OUTER_BG: &str = "#f7f6f2";
const TITLE_BG: &str = "#faf9f5";
const TITLE_FG: &str = "#28262b";
const TITLE_BORDER: &str = "#ebeae5";
const BORDER_WIDTH: f32 = 0.25;
const TITLE_PADDING: f32 = 2.5;
const BORDER_RADIUS: f32 = 1.0;

const SHADOW_OPACITY: f32 = 0.03;
const SHADOW_SPREAD: f32 = 1.0;

const BODY_BG: &str = "#ffffff";
const BODY_PADDING: f32 = 3.0;

const LN_PADDING: f32 = 2.0;
const LN_FG: &str = "#6a686b";

const TAB_WIDTH: f32 = 4.0;
const CONTENT_LINE_HEIGHT: f32 = FONT_SIZE + 1.5;
const CONTENT: &str = r#"package main

import (
	"fmt"
	"os"
)

func run() error {
	fmt.Println("hello world")
	return nil
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintf(os.Stderr, "error: %s\n", err.Error())
		os.Exit(1)
	}
}"#;

fn count_leading_tabs(line: &str) -> i8 {
    let mut count = 0;
    for c in line.chars() {
        if c == '\t' {
            count += 1;
        } else {
            break;
        }
    }
    count
}

fn shadow() -> Definitions {
    let mut drop_shadow = Element::new("feDropShadow");
    drop_shadow.assign("dx", 0);
    drop_shadow.assign("dy", 0);
    drop_shadow.assign("stdDeviation", SHADOW_SPREAD);
    drop_shadow.assign("flood-color", "black");
    drop_shadow.assign("flood-opacity", SHADOW_OPACITY);

    // filter wrapper
    let mut shadow = Element::new("filter");
    shadow.assign("id", "shadow");
    shadow.assign("x", "-30%");
    shadow.assign("y", "-30%");
    shadow.assign("width", "150%");
    shadow.assign("height", "150%");
    shadow.append(drop_shadow);

    let defs = Definitions::new().add(shadow);
    defs
}

fn run() -> std::io::Result<()> {
    let line_count = CONTENT.split("\n").count() as i8;
    let titlebar_height = TITLE_FONT_SIZE + (2.0 * TITLE_PADDING);
    let body_height = (2.0 * BODY_PADDING) + (line_count as f32 * CONTENT_LINE_HEIGHT);
    let window_height = titlebar_height + body_height;
    let full_height = window_height + (2.0 * OUTER_PADDING);
    let ln_width = TAB_WIDTH * 1.8;

    let background = Rectangle::new()
        .set("fill", OUTER_BG)
        .set("x", 0)
        .set("y", 0)
        .set("width", WIDTH)
        .set("height", full_height);

    let titlebar = Rectangle::new()
        .set("fill", TITLE_BG)
        .set("x", OUTER_PADDING)
        .set("y", OUTER_PADDING)
        .set("width", WIDTH - (2.0 * OUTER_PADDING))
        .set("height", titlebar_height)
        .set("stroke", TITLE_BORDER)
        .set("stroke-width", BORDER_WIDTH)
        .set("rx", BORDER_RADIUS)
        .set("ry", BORDER_RADIUS);

    let title = Text::new("main.go")
        .set("x", OUTER_PADDING + TITLE_PADDING)
        .set("y", OUTER_PADDING + TITLE_FONT_SIZE + TITLE_PADDING)
        .set("font-family", FONT_FAMILY)
        .set("font-weight", "medium")
        .set("font-size", TITLE_FONT_SIZE)
        .set("fill", TITLE_FG);

    let body = Rectangle::new()
        .set("fill", BODY_BG)
        .set("stroke", TITLE_BORDER)
        .set("stroke-width", BORDER_WIDTH)
        .set("rx", BORDER_RADIUS)
        .set("ry", BORDER_RADIUS)
        .set("x", OUTER_PADDING)
        .set("y", OUTER_PADDING)
        .set("width", WIDTH - (2.0 * OUTER_PADDING))
        .set("height", window_height)
        .set("filter", "url(#shadow)");

    let ln_container = Rectangle::new()
        .set("fill", TITLE_BG)
        .set("stroke", TITLE_BORDER)
        .set("stroke-width", BORDER_WIDTH)
        .set("x", OUTER_PADDING)
        .set("y", OUTER_PADDING + titlebar_height)
        .set("width", ln_width)
        .set("height", body_height);

    let defs = shadow();
    let mut document = Document::new()
        .set("viewBox", (0, 0, WIDTH, full_height))
        .add(defs)
        .add(background)
        .add(body)
        .add(titlebar)
        .add(title)
        .add(ln_container);

    // add line numbers.
    let mut y = OUTER_PADDING + titlebar_height + BODY_PADDING + FONT_SIZE;
    for i in 1..=line_count {
        let line_n = Text::new(i.to_string())
            .set("font-family", FONT_FAMILY)
            .set("font-size", TITLE_FONT_SIZE)
            .set("text-anchor", "end")
            .set("fill", LN_FG)
            .set("x", OUTER_PADDING + (2.0 * LN_PADDING) + 0.8)
            .set("y", y)
            .set("width", ln_width - (2.0 * LN_PADDING));

        document = document.add(line_n);
        y += CONTENT_LINE_HEIGHT;
    }

    let mut y = OUTER_PADDING + titlebar_height + BODY_PADDING + FONT_SIZE;
    for line in CONTENT.split("\n") {
        let indentation_level = count_leading_tabs(line);
        let x = ln_width + OUTER_PADDING + BODY_PADDING + (indentation_level as f32 * TAB_WIDTH);
        let content = Text::new(line)
            .set("font-family", FONT_FAMILY)
            .set("font-size", FONT_SIZE)
            .set("fill", TITLE_FG)
            .set("x", x)
            .set("y", y)
            .set("width", WIDTH - (2.0 * BODY_PADDING));

        document = document.add(content);
        y += CONTENT_LINE_HEIGHT;
    }

    svg::save("output.svg", &document)?;
    Ok(())
}

fn main() {
    match run() {
        Err(e) => eprintln!("error: {e}"),
        Ok(_) => println!("done"),
    };
}
