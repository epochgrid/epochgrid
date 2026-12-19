//! Parse the guide's one-line commands without invoking a shell or starting a role.
use super::Args;
use clap::Parser;

#[test]
fn first_run_examples_parse() {
    let (binary, expected) = match env!("CARGO_PKG_NAME") {
        "epochgrid-service" => ("epochgrid-service", 16),
        "epochgrid-client" => ("epochgrid", 12),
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
        // Shell pipes and redirections are outside clap. Supply representative numeric
        // values for the two typed environment variables.
        let args = line
            .split_whitespace()
            .take_while(|word| !matches!(*word, "<" | ">" | "|"))
            .map(|word| match word.trim_matches('"') {
                "$REPLICAS" => "3",
                "$CONTROL_UID" => "21002",
                other => other,
            });
        Args::try_parse_from(args)
            .unwrap_or_else(|error| panic!("first-run.md line {}: {error}", index + 1));
        count += 1;
    }
    assert_eq!(count, expected, "review first-run command coverage");
}
