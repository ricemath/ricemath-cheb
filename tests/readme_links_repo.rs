//! Repository test: the README links that point into this repository name files that exist.
//! It reads files that are not in the crate package, so Cargo.toml `include` leaves it out.

const README: &str = include_str!("../README.md");
const BASE: &str = "https://github.com/ricemath/ricemath-cheb/blob/main/";

#[test]
fn links_are_absolute_or_inside_the_page() {
    // The Languages line is fixed by tools/check_pages.py. Some targets exist only in the published tree.
    let body = README
        .lines()
        .filter(|line| !line.starts_with("**Languages:**"))
        .collect::<Vec<_>>()
        .join("\n");
    for target in body
        .split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')'))
    {
        let target = target.0;
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "{target}"
        );
        if let Some(path) = target.strip_prefix(BASE) {
            let file = path.split('#').next().unwrap_or(path);
            let found = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
            assert!(found.exists(), "{target}");
        }
    }
}
