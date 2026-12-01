mod config;
mod render;

// const CONTENT: &str = r#"package main
//
// import (
// 	"fmt"
// 	"os"
// )
//
// func run() error {
// 	fmt.Println("hello world")
// 	return nil
// }
//
// func main() {
// 	if err := run(); err != nil {
// 		fmt.Fprintf(os.Stderr, "error: %s\n", err.Error())
// 		os.Exit(1)
// 	}
// }"#;

const CONTENT: &str = r#"#!/bin/env python3

def main() -> None:
    print("hello world")


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
    	print("ctrl+c: exiting...")
"#;

fn run() -> std::io::Result<()> {
    let doc = render::render_document(CONTENT);
    svg::save("generated/output.svg", &doc)?;
    Ok(())
}

fn main() {
    match run() {
        Err(e) => eprintln!("error: {e}"),
        Ok(_) => println!("done"),
    };
}
