//! Snapshot tests of the generated files. Run with `UPDATE_FIXTURES=1` to rewrite the fixtures.

mod common;

use std::path::PathBuf;

use ziggy::generate;

fn assert_fixture(name: &str, actual: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);

    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, actual).unwrap();
        return;
    }

    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("can't read {}: {error}", path.display()));
    assert_eq!(actual, expected, "{name} differs from its fixture");
}

#[test]
fn the_generated_files_match_their_fixtures() {
    let generated = generate(
        &common::routes(),
        &common::config(),
        "http://ziggy.test",
        None,
    )
    .unwrap();

    assert_fixture("ziggy.js", &generated.ziggy.to_js());
    assert_fixture("ziggy.d.ts", &generated.ziggy.to_types());
    assert_fixture("ziggy.json", &format!("{}\n", generated.ziggy.to_json()));
}

#[test]
fn routes_without_names_are_reported() {
    let generated = generate(
        &common::routes(),
        &common::config(),
        "http://ziggy.test",
        None,
    )
    .unwrap();
    let skipped: Vec<&str> = generated
        .skipped
        .iter()
        .map(|skipped| skipped.route.uri.as_str())
        .collect();

    assert_eq!(
        skipped,
        [
            "/articles",
            "/about",
            "/api/version",
            "/_workflow/resume",
            "/{fallback}"
        ]
    );
}

#[test]
fn generating_is_deterministic() {
    let first = generate(
        &common::routes(),
        &common::config(),
        "http://ziggy.test",
        None,
    )
    .unwrap();
    let mut reversed = common::routes();
    reversed.reverse();
    let second = generate(&reversed, &common::config(), "http://ziggy.test", None).unwrap();

    // Reversing changes which `posts::index` URI comes first, so compare without it.
    let without = |generated: &ziggy::Generated| {
        generated
            .ziggy
            .routes
            .iter()
            .filter(|(name, _)| name != "posts.index")
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(without(&first), without(&second));
    assert_eq!(
        first.ziggy.to_js(),
        generate(
            &common::routes(),
            &common::config(),
            "http://ziggy.test",
            None
        )
        .unwrap()
        .ziggy
        .to_js()
    );
}
