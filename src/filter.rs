//! Filtering routes by name with `only`, `except`, and groups, as PHP Ziggy does.

use std::fmt;

use crate::config::ZiggyConfig;

/// Why the configured filters can't be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterError {
    /// Both `only` and `except` are set.
    OnlyAndExcept,
    /// No group has the given name.
    UnknownGroup(String),
}

impl fmt::Display for FilterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OnlyAndExcept => f.write_str("Ziggy's `only` and `except` can't both be set"),
            Self::UnknownGroup(group) => write!(f, "there is no Ziggy group named `{group}`"),
        }
    }
}

impl std::error::Error for FilterError {}

/// Keep the routes that the configuration's group, `only`, or `except` patterns select. A group
/// replaces `only` and `except`.
///
/// # Errors
///
/// Fails when the group doesn't exist, or when both `only` and `except` are set.
pub fn apply<T>(
    routes: Vec<T>,
    name: impl Fn(&T) -> &str,
    config: &ZiggyConfig,
    group: Option<&str>,
) -> Result<Vec<T>, FilterError> {
    if let Some(group) = group {
        let patterns = config
            .group_patterns(group)
            .ok_or_else(|| FilterError::UnknownGroup(group.to_owned()))?;

        return Ok(routes
            .into_iter()
            .filter(|route| includes(patterns, name(route)))
            .collect());
    }

    match (config.only.is_empty(), config.except.is_empty()) {
        (false, false) => Err(FilterError::OnlyAndExcept),
        (false, true) => Ok(routes
            .into_iter()
            .filter(|route| includes(&config.only, name(route)))
            .collect()),
        (true, false) => Ok(routes
            .into_iter()
            .filter(|route| {
                !config
                    .except
                    .iter()
                    .any(|pattern| is_match(pattern, name(route)))
            })
            .collect()),
        (true, true) => Ok(routes),
    }
}

/// Whether include patterns select the name. A pattern starting with `!` excludes the names it
/// matches, and when every pattern does, every other name is included.
#[must_use]
pub fn includes<S: AsRef<str>>(patterns: &[S], name: &str) -> bool {
    let negated = |pattern: &str| {
        pattern
            .strip_prefix('!')
            .is_some_and(|pattern| is_match(pattern, name))
    };

    if patterns.iter().any(|pattern| negated(pattern.as_ref())) {
        return false;
    }
    if patterns
        .iter()
        .all(|pattern| pattern.as_ref().starts_with('!'))
    {
        return true;
    }

    patterns
        .iter()
        .any(|pattern| !pattern.as_ref().starts_with('!') && is_match(pattern.as_ref(), name))
}

/// Whether the name matches a pattern in which `*` matches any text, dots included, as Laravel's
/// `Str::is` does.
#[must_use]
pub fn is_match(pattern: &str, name: &str) -> bool {
    let Some((first, rest)) = pattern.split_once('*') else {
        return pattern == name;
    };
    let Some(mut remaining) = name.strip_prefix(first) else {
        return false;
    };

    let mut parts: Vec<&str> = rest.split('*').collect();
    let last = parts.pop().unwrap_or_default();
    for part in parts {
        match remaining.find(part) {
            Some(index) => remaining = &remaining[index + part.len()..],
            None => return false,
        }
    }

    remaining.len() >= last.len() && remaining.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: &[&str] = &[
        "home",
        "posts.index",
        "posts.show",
        "admin.users.index",
        "admin.users.show",
    ];

    fn filtered(config: &ZiggyConfig, group: Option<&str>) -> Vec<&'static str> {
        apply(NAMES.to_vec(), |name| name, config, group).unwrap()
    }

    #[test]
    fn wildcards_match_any_text() {
        assert!(is_match("posts.*", "posts.index"));
        assert!(is_match("*.index", "admin.users.index"));
        assert!(is_match("admin.*.show", "admin.users.show"));
        assert!(is_match("*", "home"));
        assert!(is_match("home", "home"));
        assert!(!is_match("home", "homes"));
        assert!(!is_match("posts.*", "admin.posts.index"));
        assert!(!is_match("a*a", "a"));
        assert!(!is_match("Posts.*", "posts.index"));
    }

    #[test]
    fn nothing_configured_keeps_every_route() {
        assert_eq!(filtered(&ZiggyConfig::default(), None), NAMES);
    }

    #[test]
    fn only_keeps_matching_routes() {
        let mut config = ZiggyConfig::default();
        config.only(["posts.*", "home"]);

        assert_eq!(
            filtered(&config, None),
            ["home", "posts.index", "posts.show"]
        );
    }

    #[test]
    fn only_can_exclude_with_a_bang() {
        let mut config = ZiggyConfig::default();
        config.only(["admin.*", "!admin.users.show"]);

        assert_eq!(filtered(&config, None), ["admin.users.index"]);
    }

    #[test]
    fn only_with_just_exclusions_keeps_everything_else() {
        let mut config = ZiggyConfig::default();
        config.only(["!admin.*"]);

        assert_eq!(
            filtered(&config, None),
            ["home", "posts.index", "posts.show"]
        );
    }

    #[test]
    fn except_drops_matching_routes() {
        let mut config = ZiggyConfig::default();
        config.except(["admin.*"]);

        assert_eq!(
            filtered(&config, None),
            ["home", "posts.index", "posts.show"]
        );
    }

    #[test]
    fn only_and_except_together_are_an_error() {
        let mut config = ZiggyConfig::default();
        config.only(["posts.*"]).except(["admin.*"]);

        assert_eq!(
            apply(NAMES.to_vec(), |name| name, &config, None),
            Err(FilterError::OnlyAndExcept)
        );
    }

    #[test]
    fn groups_replace_only_and_except() {
        let mut config = ZiggyConfig::default();
        config.except(["posts.*"]).group("admin", ["admin.*"]);

        assert_eq!(
            filtered(&config, Some("admin")),
            ["admin.users.index", "admin.users.show"]
        );
    }

    #[test]
    fn unknown_groups_are_an_error() {
        assert_eq!(
            apply(
                NAMES.to_vec(),
                |name| name,
                &ZiggyConfig::default(),
                Some("missing")
            ),
            Err(FilterError::UnknownGroup("missing".to_owned()))
        );
    }
}
