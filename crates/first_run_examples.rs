//! Parse the guide's one-line commands without invoking a shell or starting a role.
use super::Args;
use clap::Parser;

#[test]
fn first_run_examples_parse() {
    let (binary, expected) = match env!("CARGO_PKG_NAME") {
        "epochgrid-service" => ("epochgrid-service", 9),
        "epochgrid-client" => ("epochgrid", 10),
        other => panic!("unexpected package {other}"),
    };
    let mut count = 0;
    for (index, line) in include_str!("../docs/operator/first-run.md")
        .lines()
        .enumerate()
    {
        if line.split_whitespace().next() != Some(binary) {
            continue;
        }
        // The guide uses simple placeholders. Only the enrollment example
        // has shell redirection, which the CLI itself never sees.
        let command = line.strip_suffix(" < \"$TOKEN_FILE\"").unwrap_or(line);
        let args = command
            .split_whitespace()
            .map(|word| word.trim_matches('"'));
        Args::try_parse_from(args)
            .unwrap_or_else(|error| panic!("first-run.md line {}: {error}", index + 1));
        count += 1;
    }
    assert_eq!(count, expected, "review first-run command coverage");
}
