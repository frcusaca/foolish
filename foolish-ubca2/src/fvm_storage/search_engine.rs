//! The search engine: the candidate-navigation and predicate-matching machinery `SearchFir`'s
//! dispatch (`mod search_dispatch`) drives during a search step.

use super::{Equality, FVMStorage, FirCursor, FirPointer, FirSpec, default_equal};

use foolish_core::fir::Nyes;
use regex::Regex;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;

/// The characters that give a pattern a meaning beyond itself. A pattern holding none of them is a plain
/// name: as `^name$` it matches exactly the name `name` and nothing else, so it needs no regex at all.
/// (`#`, `&`, `-` and `~` mean something only inside a bracketed class, and `[` is in this set.)
const REGEX_METACHARACTERS: &[char] = &[
    '\\', '.', '+', '*', '?', '(', ')', '|', '[', ']', '{', '}', '^', '$',
];

/// How many compiled patterns one thread keeps. Past it the cache is emptied; a program asks for a few
/// dozen distinct patterns, so the bound is only a guard against an unbounded stream of them.
const PATTERN_CACHE_LIMIT: usize = 512;

thread_local! {
    /// Compiled patterns by pattern text; `None` records a pattern that is not a valid regex.
    static PATTERN_CACHE: RefCell<HashMap<String, Option<Regex>>> = RefCell::new(HashMap::new());
}

/// Whether `pattern` matches `stmt_name` by regex, on the terms of [`matches_pattern`]. The pattern is
/// compiled once per thread and then looked up.
fn regex_matches(stmt_name: &str, pattern: &str) -> bool {
    PATTERN_CACHE.with_borrow_mut(|cache| {
        if let Some(compiled) = cache.get(pattern) {
            return compiled.as_ref().is_some_and(|re| re.is_match(stmt_name));
        }
        super::stepper::bump(&super::stepper::HOT.regex_compiles, 1);
        let compiled = if pattern.contains('^') || pattern.contains('$') {
            Regex::new(pattern)
        } else {
            Regex::new(&format!("^{pattern}$"))
        }
        .ok();
        let matched = compiled.as_ref().is_some_and(|re| re.is_match(stmt_name));
        if cache.len() >= PATTERN_CACHE_LIMIT {
            cache.clear();
        }
        cache.insert(pattern.to_owned(), compiled);
        matched
    })
}

/// The one name `pattern` matches, when it matches exactly one: a pattern with no metacharacter is that
/// name, and `^name$` over such a name is the same pattern written anchored (the form a written search
/// is stored in). `None` for anything that is a regular expression in earnest.
///
/// Proof that `^name$` matches only `name`: `name` holds none of `\ . + * ? ( ) | [ ] { } ^ $`, so the
/// regex is a literal; `^` and `$` (no multi-line flag) pin it to the whole haystack.
pub(crate) fn plain_name(pattern: &str) -> Option<&str> {
    let name = match pattern.strip_prefix('^').and_then(|rest| rest.strip_suffix('$')) {
        Some(inner) => inner,
        None => pattern,
    };
    (!name.contains(REGEX_METACHARACTERS)).then_some(name)
}

/// Exact match, or a regex match if `pattern` isn't already anchored. A pattern with no regex
/// metacharacter is a plain name and matches only itself, so the equality test settles it; any other
/// pattern is matched as a regular expression (`^pattern$`, or `pattern` as written when it holds `^` or
/// `$`), and a pattern that is not a valid regex matches nothing but an identical name.
pub(crate) fn matches_pattern(stmt_name: &str, pattern: &str) -> bool {
    use super::stepper::{HOT, bump};
    bump(&HOT.pattern_matches, 1);
    if stmt_name == pattern {
        return true;
    }
    if !pattern.contains(REGEX_METACHARACTERS) {
        return false;
    }
    regex_matches(stmt_name, pattern)
}

/// Where a Navigator starts scanning from.
#[expect(
    dead_code,
    reason = "never constructed — BraneNavigator::new takes an explicit forward flag \
              directly instead of going through this type"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CursorSource {
    Contextless,
    Contexted,
}

/// The result of applying a predicate to a single candidate statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MatchOutcome {
    Approve,
    Reject,
    NkStop,
    /// The candidate matches the predicate's name or position, but its body is not constanic yet, so
    /// whether it is the answer is not ready to be read (FOOP-07 §4.2: a search over a waiting thing waits).
    Pending,
}

/// Result of the core scan loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ScanOutcome {
    Found(FirPointer),
    NkStop,
    Miss,
    /// The scan met a candidate that matches but is not yet constanic. The scan stops there: nothing
    /// beyond it is offered, since the candidate might be the answer. The caller leaves the search waiting.
    Pending(FirPointer),
}

/// Match predicates for the ContextfulSearch engine.
///
/// Each variant reads a different facet of the candidate statement FIR.
/// The candidate is the *full* statement — name, body/value, line
/// number, parent, NYES — everything reachable from the statement
/// `FirPointer` via `&FVMStorage`.
#[derive(Debug)]
pub(crate) enum SearchPredicate {
    /// Name-match: `?name` / `~name` / `.name`. Reads the candidate's name.
    Name { pattern: String },
    /// Value-match: `?=v` / `~=v`. Reads the candidate's body integer value.
    Value { pattern: FirPointer },
    /// Atomic name+value: `?name=v` / `~name=v`. Both gates on the same candidate.
    NameValue { name: String, value: FirPointer },
    /// Positional index: `#N`. Reads the candidate's position in the scan. The only predicate
    /// `IndexFir`'s own dispatch constructs — `^`/`$` head/tail both compile down to an `Index` with
    /// the appropriate offset (`0` for head, a tail-relative negative offset for tail) rather than to
    /// `Head`/`Tail` below.
    Index(i32),
    /// First position: `^`. Matches when position == 0. Never
    /// constructed by production code — see `Index`'s doc comment above.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "no production caller builds this variant — IndexFir compiles ^/$ down to Index instead"
        )
    )]
    Head,
    /// Last position: `$`. Matches when position == total - 1. Never
    /// constructed by production code — see `Index`'s doc comment above.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "no production caller builds this variant — IndexFir compiles ^/$ down to Index instead"
        )
    )]
    Tail,
}

/// Context passed to the predicate during a scan.
#[derive(Debug, Clone)]
pub(crate) struct ScanCtx {
    /// 0-based position of the current candidate within its home brane.
    pub(crate) position: usize,
    /// Total number of candidates in the home brane.
    pub(crate) total: usize,
}

impl SearchPredicate {
    /// Apply this predicate to a candidate statement.
    pub(crate) fn matches(
        &self,
        storage: &FVMStorage,
        candidate: FirPointer,
        ctx: &ScanCtx,
    ) -> MatchOutcome {
        match self {
            Self::Name { pattern } => {
                // Matches against searchable_name (the full characterized LHS as one string) — a plain
                // pattern naturally won't match a characterized name, and a '-bearing pattern matches
                // only the identically-characterized name. See Identifier::searchable_name.
                let name = match FirCursor::new(candidate, storage).as_stmt_identifier() {
                    Some(id) => id.searchable_name(),
                    None => return MatchOutcome::Reject,
                };
                if !matches_pattern(name, pattern) {
                    return MatchOutcome::Reject;
                }
                check_body_nyes(storage, candidate)
            }
            Self::Value { pattern } => {
                let body = match storage.foolish_children(candidate).first().copied() {
                    Some(b) => b,
                    None => return MatchOutcome::Reject,
                };
                match default_equal(storage, body, *pattern) {
                    Equality::Equal => MatchOutcome::Approve,
                    Equality::NotEqual => MatchOutcome::Reject,
                    Equality::Unknowable => MatchOutcome::NkStop,
                }
            }
            Self::NameValue { name, value } => {
                let stmt_name = match FirCursor::new(candidate, storage).as_stmt_identifier() {
                    Some(id) => id.searchable_name(),
                    None => return MatchOutcome::Reject,
                };
                if !matches_pattern(stmt_name, name) {
                    return MatchOutcome::Reject;
                }
                let body = match storage.foolish_children(candidate).first().copied() {
                    Some(b) => b,
                    None => return MatchOutcome::Reject,
                };
                match default_equal(storage, body, *value) {
                    Equality::Equal => MatchOutcome::Approve,
                    Equality::NotEqual => MatchOutcome::Reject,
                    Equality::Unknowable => MatchOutcome::NkStop,
                }
            }
            Self::Index(offset) => {
                let target = if *offset >= 0 {
                    *offset as usize
                } else if ctx.total == 0 {
                    return MatchOutcome::Reject;
                } else {
                    (ctx.total as i32 + offset) as usize
                };
                if ctx.position == target {
                    check_body_nyes(storage, candidate)
                } else {
                    MatchOutcome::Reject
                }
            }
            Self::Head => {
                if ctx.position == 0 {
                    check_body_nyes(storage, candidate)
                } else {
                    MatchOutcome::Reject
                }
            }
            Self::Tail => {
                if ctx.total > 0 && ctx.position == ctx.total - 1 {
                    check_body_nyes(storage, candidate)
                } else {
                    MatchOutcome::Reject
                }
            }
        }
    }

    /// Like [`Self::matches`] but skips the body-NYES gate.
    ///
    /// For positional/name-only predicates (Index, Head, Tail, Name) the
    /// candidate's body constanic state is irrelevant — the caller decides
    /// what to do. Value/NameValue predicates delegate to [`Self::matches`]
    /// because they need the body constanic to compare values.
    pub(crate) fn matches_no_body_check(
        &self,
        storage: &FVMStorage,
        candidate: FirPointer,
        ctx: &ScanCtx,
    ) -> MatchOutcome {
        match self {
            Self::Name { pattern } => {
                let name = match FirCursor::new(candidate, storage).as_stmt_identifier() {
                    Some(id) => id.searchable_name(),
                    None => return MatchOutcome::Reject,
                };
                if !matches_pattern(name, pattern) {
                    return MatchOutcome::Reject;
                }
                MatchOutcome::Approve
            }
            Self::Index(offset) => {
                let target = if *offset >= 0 {
                    *offset as usize
                } else if ctx.total == 0 {
                    return MatchOutcome::Reject;
                } else {
                    (ctx.total as i32 + offset) as usize
                };
                if ctx.position == target {
                    MatchOutcome::Approve
                } else {
                    MatchOutcome::Reject
                }
            }
            Self::Head => {
                if ctx.position == 0 {
                    MatchOutcome::Approve
                } else {
                    MatchOutcome::Reject
                }
            }
            Self::Tail => {
                if ctx.total > 0 && ctx.position == ctx.total - 1 {
                    MatchOutcome::Approve
                } else {
                    MatchOutcome::Reject
                }
            }
            // Value/NameValue need body constanic for comparison.
            _ => self.matches(storage, candidate, ctx),
        }
    }
}

/// Check a candidate's body NYES after it passes positional/name gates. A pre-constanic body is a
/// candidate that is not ready yet (a contexted FORWARD search reaches statements the stepper has not
/// stepped): → Pending, never a panic. NK → NkStop. Otherwise → Approve.
fn check_body_nyes(storage: &FVMStorage, candidate: FirPointer) -> MatchOutcome {
    let nyes = storage
        .foolish_children(candidate)
        .first()
        .map(|&b| storage.get_nyes(b));
    match nyes {
        Some(n) if !n.is_constanic() => MatchOutcome::Pending,
        Some(Nyes::Nk) => MatchOutcome::NkStop,
        _ => MatchOutcome::Approve,
    }
}

/// Navigator contract: yields candidate statements as (`FirPointer`,
/// brane_position), with two correctness requirements:
///
/// 1. **Correctly ordered** — the one mandated order.
/// 2. **Complete** — every reachable candidate, exactly once, then stops.
pub(crate) trait CandidateNavigator {
    /// Yield the next candidate as (statement `FirPointer`, 0-based brane position).
    fn next_candidate(&mut self) -> Option<(FirPointer, usize)>;
    /// Total number of candidates in the source.
    fn total(&self) -> usize;
}

/// Iterates a brane's statements in order, forward or backward. A brane or a concatenation helper holds
/// its statements as one list, which the navigator borrows from the arena; only a concatenation, whose
/// statements are spread over its helpers, has them gathered into a list of its own.
#[derive(Debug)]
pub(crate) struct BraneNavigator<'s> {
    children: Cow<'s, [FirPointer]>,
    pos: usize,
    forward: bool,
    done: bool,
}

impl<'s> BraneNavigator<'s> {
    pub(crate) fn new(storage: &'s FVMStorage, brane: FirPointer, forward: bool) -> Self {
        let cursor = FirCursor::new(brane, storage);
        let children = match storage.get(brane) {
            // `stmt_count` and `stmt_at` read exactly this list for these two kinds.
            FirSpec::Brane { .. } | FirSpec::ConcatHelper => Cow::Borrowed(storage.foolish_children(brane)),
            _ => {
                let len = cursor.stmt_count().unwrap_or(0);
                Cow::Owned((0..len).filter_map(|i| cursor.stmt_at(i)).collect())
            }
        };
        let len = children.len();
        let start = if forward || len == 0 { 0 } else { len - 1 };
        Self {
            children,
            pos: start,
            forward,
            done: len == 0,
        }
    }

    pub(crate) fn set_range(&mut self, start: usize, end: usize) {
        if start > end || start >= self.children.len() {
            self.done = true;
            return;
        }
        let end = end.min(self.children.len() - 1);
        if self.forward {
            self.pos = start;
            self.done = false;
        } else {
            self.pos = end;
            self.done = false;
        }
    }
}

impl CandidateNavigator for BraneNavigator<'_> {
    fn next_candidate(&mut self) -> Option<(FirPointer, usize)> {
        if self.done || self.pos >= self.children.len() {
            return None;
        }
        let brane_pos = self.pos;
        let candidate = self.children[brane_pos];
        // Advance cursor.
        if self.forward {
            self.pos += 1;
            if self.pos >= self.children.len() {
                self.done = true;
            }
        } else if self.pos == 0 {
            self.done = true;
        } else {
            self.pos -= 1;
        }
        Some((candidate, brane_pos))
    }

    fn total(&self) -> usize {
        self.children.len()
    }
}

/// The core scan loop of the ContextfulSearch engine: if a candidate's predicate returns `NkStop`, the
/// scan halts and the search itself becomes NK. Returns `Miss` when all candidates are exhausted with
/// no match. The caller decides the settlement: anchored → NK, unanchored → ECONSTANIC.
pub(crate) fn contextful_search_scan(
    storage: &FVMStorage,
    nav: &mut dyn CandidateNavigator,
    predicate: &SearchPredicate,
) -> ScanOutcome {
    let total = nav.total();
    while let Some((candidate, position)) = nav.next_candidate() {
        let ctx = ScanCtx { position, total };
        match predicate.matches(storage, candidate, &ctx) {
            MatchOutcome::Approve => return ScanOutcome::Found(candidate),
            MatchOutcome::Reject => {}
            MatchOutcome::NkStop => return ScanOutcome::NkStop,
            MatchOutcome::Pending => return ScanOutcome::Pending(candidate),
        }
    }
    ScanOutcome::Miss
}

/// Like [`contextful_search_scan`] but uses [`SearchPredicate::matches_no_body_check`] — for
/// contextless searches (`IndexFir`, `SearchFir` name search) where body settling is the caller's
/// responsibility.
pub(crate) fn contextful_search_scan_no_body_check(
    storage: &FVMStorage,
    nav: &mut dyn CandidateNavigator,
    predicate: &SearchPredicate,
) -> ScanOutcome {
    let total = nav.total();
    while let Some((candidate, position)) = nav.next_candidate() {
        let ctx = ScanCtx { position, total };
        match predicate.matches_no_body_check(storage, candidate, &ctx) {
            MatchOutcome::Approve => return ScanOutcome::Found(candidate),
            MatchOutcome::Reject => {}
            MatchOutcome::NkStop => return ScanOutcome::NkStop,
            MatchOutcome::Pending => return ScanOutcome::Pending(candidate),
        }
    }
    ScanOutcome::Miss
}

#[cfg(test)]
mod matches_pattern_tests {
    //! Pins the meaning of [`matches_pattern`] so that its implementation (a plain-name fast path and a
    //! cache of compiled patterns) can change without changing a single result. Every case below passed
    //! on the implementation that compiled `^pattern$` (or `pattern`, when it holds `^` or `$`) per call.
    use super::matches_pattern;

    #[track_caller]
    fn yes(name: &str, pattern: &str) {
        assert!(
            matches_pattern(name, pattern),
            "{pattern:?} should match {name:?}"
        );
    }

    #[track_caller]
    fn no(name: &str, pattern: &str) {
        assert!(
            !matches_pattern(name, pattern),
            "{pattern:?} should NOT match {name:?}"
        );
    }

    #[test]
    fn plain_name_reads_the_one_name_a_pattern_matches() {
        use super::plain_name;
        assert_eq!(plain_name("n"), Some("n"));
        assert_eq!(plain_name("^n$"), Some("n"));
        assert_eq!(plain_name("^'True$"), Some("'True"));
        assert_eq!(plain_name("'eq"), Some("'eq"));
        assert_eq!(plain_name("^$"), Some(""));
        assert_eq!(plain_name(""), Some(""));
        for regex in [
            "^n", "n$", "^", "$", "^a|b$", "^a.$", "a*", "^(a)$", "[a]", "^a\\$", "a\\b", "^^a$", "^a$$",
        ] {
            assert_eq!(plain_name(regex), None, "{regex:?} is a regular expression");
        }
        // Wherever it answers, matching is equality with that name (checked against the regex engine).
        // (A name that is the pattern's own text matches by the equality test first: `matches_pattern("^n$",
        // "^n$")` is true. No identifier holds `^` or `$`, but the shortcut in `ab_search_by_pattern` guards
        // it anyway. That name is left out here.)
        let names = ["n", "'True", "", "nn", "an", "n ", "'eq", "a|b"];
        for pattern in ["n", "^n$", "^'True$", "'eq", "^$", "", "^nn$"] {
            let name = plain_name(pattern).expect("plain");
            for candidate in names {
                assert_eq!(
                    matches_pattern(candidate, pattern),
                    candidate == name,
                    "{pattern:?} against {candidate:?}"
                );
            }
        }
    }

    #[test]
    fn plain_name_matches_only_itself() {
        yes("n", "n");
        yes("rows", "rows");
        no("rows", "row");
        no("row", "rows");
        no("rows", "ows");
        no("xrows", "rows");
        no("a", "b");
        no("", "a");
    }

    #[test]
    fn plain_name_is_case_sensitive_and_spaces_count() {
        no("Rows", "rows");
        yes("a b", "a b");
        no("a  b", "a b");
    }

    #[test]
    fn characterized_names_match_only_the_identical_characterization() {
        yes("'True", "'True");
        no("True", "'True");
        no("'True", "True");
        yes("tag'x", "tag'x");
        no("tag'y", "tag'x");
    }

    #[test]
    fn unicode_names_match_literally() {
        // The CLI prints `ˍ` (U+02CD) for `_`; a name may contain it, and it is no metacharacter.
        yes("belowˍ10", "belowˍ10");
        no("belowˍ10", "below_10");
        no("below_10", "belowˍ10");
        yes("日本語", "日本語");
        no("日本語x", "日本語");
        yes("Ωmega", "Ωmega");
        no("ωmega", "Ωmega");
        yes("כן", "כן");
    }

    #[test]
    fn hyphen_hash_ampersand_tilde_are_literal_in_a_name() {
        yes("a-b", "a-b");
        no("a-c", "a-b");
        yes("a#b", "a#b");
        yes("a&b", "a&b");
        yes("a~b", "a~b");
        no("a~~b", "a~b");
    }

    #[test]
    fn regex_pattern_is_anchored_at_both_ends() {
        yes("abc", "a.c");
        no("abcd", "a.c");
        no("xabc", "a.c");
        yes("xxx", "x+");
        no("xxy", "x+");
        yes("b", "[abc]");
        no("d", "[abc]");
        no("bb", "[abc]");
        yes("ab", "a(b)");
        yes("abbb", "ab{3}");
        no("abb", "ab{3}");
        yes("a1", r"a\d");
        no("ab", r"a\d");
        yes("cat", "cat|dog|bird");
    }

    #[test]
    fn alternation_is_anchored_only_at_its_outer_ends() {
        // The pattern is wrapped as `^a|b$`, not `^(a|b)$`: the first alternative is anchored at the
        // start only, the second at the end only. A quirk of the present meaning, pinned as it is.
        yes("a", "a|b");
        yes("b", "a|b");
        yes("ab", "a|b");
        yes("ax", "a|b");
        yes("xb", "a|b");
        no("xyz", "a|b");
        no("xbx", "a|b");
    }

    #[test]
    fn metacharacters_are_literal_when_the_name_equals_the_pattern() {
        // Equality is tried first, so a pattern that is itself a name compares as that name.
        yes("a.c", "a.c");
        yes("a+b", "a+b");
        yes("(", "(");
        yes("[", "[");
        yes("a*", "a*");
        yes("a?", "a?");
        yes("a|b", "a|b");
    }

    #[test]
    fn metacharacters_in_a_pattern_act_as_a_regex_when_the_name_differs() {
        yes("abc", "a.c");
        yes("aab", "a+b");
        no("a+b", "a+b?c");
        yes("ac", "ab?c");
        no("a.c", r"a\.d");
    }

    #[test]
    fn escaped_metacharacter_matches_the_literal_character_only() {
        yes("a.c", r"a\.c");
        no("abc", r"a\.c");
        yes("a+b", r"a\+b");
        no("aab", r"a\+b");
        yes("a$b", r"a\$b");
        yes("a^b", r"a\^b");
        yes("a(b", r"a\(b");
    }

    #[test]
    fn pattern_holding_caret_or_dollar_is_unanchored() {
        // With `^` or `$` the pattern is used as written: a substring search, not a whole-name match.
        yes("abc", "^ab");
        no("abc", "^bc");
        yes("abc", "bc$");
        no("abc", "ab$");
        yes("abc", "^abc$");
        no("abcd", "^abc$");
        yes("abc", "b$|^a");
        no("xyz", "^a");
        // No `^`/`$`: the same text without the anchor is anchored both ends.
        no("abc", "ab");
        no("abc", "bc");
    }

    #[test]
    fn newline_in_a_name_is_not_swallowed_by_dollar() {
        no("a\n", "a");
        no("a\n", "a$");
        yes("a\n", "a\n");
    }

    #[test]
    fn empty_pattern_matches_only_the_empty_name() {
        yes("", "");
        no("a", "");
        no(" ", "");
    }

    #[test]
    fn invalid_regex_matches_nothing_but_an_identical_name() {
        no("a", "(");
        no("(", "(a");
        no("a", "[");
        no("ab", "a{2");
        yes("(", "(");
        yes("[a", "[a");
        // Asked again, the verdict is the same.
        no("a", "(");
        no("a", "(");
    }

    #[test]
    fn repeated_and_interleaved_patterns_keep_their_meaning() {
        for _ in 0..3 {
            yes("abc", "a.c");
            no("abd", "a.d?c");
            yes("abc", "^ab");
            no("abc", "ab");
            no("a", "(");
            yes("n", "n");
        }
    }

    #[test]
    fn a_great_many_distinct_patterns_each_keep_their_meaning() {
        // Far more distinct regex patterns than any bounded cache holds; each is asked twice, with the
        // first-asked patterns long evicted by the time they are asked again.
        for _ in 0..2 {
            for i in 0..3000 {
                let pattern = format!("p{i}.");
                yes(&format!("p{i}x"), &pattern);
                no(&format!("p{i}xy"), &pattern);
                no(&format!("q{i}x"), &pattern);
            }
        }
    }
}
