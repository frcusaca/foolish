//! The parser's nesting limit (FOOP-37 §11): a deeply nested SOURCE is a clean parse error, never a native
//! stack overflow. Every test that builds a deep program runs it on a 2 MiB thread, the smallest stack the
//! test harness gives a test: an overflow there aborts the whole test process, so a passing run is the proof.

use crate::{Astn, MAX_NESTING, MAX_TREE_HEIGHT, parse};

const SMALL_STACK: usize = 2 * 1024 * 1024;

fn on_small_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(SMALL_STACK)
        .spawn(work)
        .expect("thread spawns")
        .join()
        .expect("the parse must not panic")
}

/// A program whose nesting depth (the outer brane counts as level 1) is exactly `levels`.
fn nested(kind: &str, levels: usize) -> String {
    let inner = levels - 1;
    match kind {
        "paren" => format!("{{ r0 = {}1{}; }}", "(".repeat(inner), ")".repeat(inner)),
        "mark1" => format!("{{ r0 = {}1{}; }}", "< ".repeat(inner), " >".repeat(inner)),
        "mark2" => format!("{{ r0 = {}1{}; }}", "<< ".repeat(inner), " >>".repeat(inner)),
        "mark3" => format!("{{ r0 = {}1{}; }}", "<<< ".repeat(inner), " >>>".repeat(inner)),
        "brane" => format!(
            "{{ {}{{ }}{} }}",
            "b = { ".repeat(inner - 1),
            " }".repeat(inner - 1)
        ),
        "at" => format!("{{ r0 = {}x; }}", "@".repeat(inner)),
        "if" => format!(
            "{{ r0 = {}1{}; }}",
            "if 1 then ".repeat(inner),
            " fi".repeat(inner)
        ),
        other => panic!("unknown kind {other}"),
    }
}

const KINDS: [&str; 7] = ["paren", "mark1", "mark2", "mark3", "brane", "at", "if"];

fn refusal(source: String) -> String {
    match on_small_stack(move || parse(&source)) {
        Ok(_) => panic!("expected the nesting limit to refuse this program"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn nesting_exactly_at_the_limit_parses() {
    for kind in KINDS {
        let source = nested(kind, MAX_NESTING);
        let parsed = on_small_stack(move || parse(&source).map(|asts| asts.len()));
        assert_eq!(
            parsed.unwrap_or_else(|e| panic!("{kind} at the limit: {e}")),
            1,
            "{kind}"
        );
    }
}

#[test]
fn nesting_one_past_the_limit_is_a_syntax_error_naming_the_limit() {
    for kind in KINDS {
        let message = refusal(nested(kind, MAX_NESTING + 1));
        assert!(
            message.contains(&format!("nesting too deep (limit {MAX_NESTING}")),
            "{kind}: {message}"
        );
    }
}

#[test]
fn a_hundred_thousand_levels_is_refused_not_a_crash() {
    // P1/P2 of docs/todo/oracle2: 530 parentheses or 390 branes used to abort the process.
    for kind in KINDS {
        let message = refusal(nested(kind, 100_000));
        assert!(message.contains("nesting too deep (limit"), "{kind}: {message}");
    }
}

/// `{ r0 = 1 + 1 + ... }` with `terms` ones: height = brane + assignment + (terms - 1) sums + leaf.
fn flat_sum(terms: usize) -> String {
    format!("{{ r0 = 1{}; }}", " + 1".repeat(terms - 1))
}

#[test]
fn a_flat_sum_is_limited_by_the_height_of_its_tree() {
    let most = MAX_TREE_HEIGHT - 2;
    let source = flat_sum(most);
    assert!(on_small_stack(move || parse(&source).is_ok()), "{most} terms fit");
    let message = refusal(flat_sum(most + 1));
    assert!(
        message.contains(&format!("nesting too deep (limit {MAX_TREE_HEIGHT}")),
        "{message}"
    );
}

#[test]
fn a_million_term_sum_is_refused_without_building_the_tree() {
    let message = refusal(flat_sum(1_000_000));
    assert!(message.contains("nesting too deep (limit"), "{message}");
}

#[test]
fn every_chain_shape_is_limited() {
    let links = MAX_TREE_HEIGHT + 10;
    let chains = [
        format!("{{ t = {{ b = 1 }}; r0 = t{}; }}", ".b".repeat(links)),
        format!("{{ r0 = 1{}; }}", " * 1".repeat(links)),
        format!("{{ t = {{ a = 1 }}; r0 = t{}; }}", "#1".repeat(links)),
        format!("{{ t = {{ a = 1 }}; r0 = t{}; }}", "^".repeat(links)),
        format!("{{ r0 = 1{}; }}", " - 1 * 1".repeat(links)),
    ];
    for source in chains {
        let message = refusal(source);
        assert!(message.contains("nesting too deep (limit"), "{message}");
    }
}

#[test]
fn chains_inside_nests_are_limited_by_the_total_height_not_each_part() {
    // 100 levels (under the nesting limit) each carrying a 100-term chain: height about 10 000.
    let chain = format!("1{}", " + 1".repeat(99));
    let source = format!(
        "{{ r0 = {}{chain}{}; }}",
        "(".repeat(100),
        format!(") + {chain}").repeat(100)
    );
    let message = refusal(source);
    assert!(message.contains("nesting too deep (limit"), "{message}");
}

#[test]
fn a_program_inside_both_limits_still_parses() {
    let source = "{ t = { b = { b = { x = 7 } } }; r0 = t.b.b.x + (1 + 2) * <3>; }".to_string();
    assert!(on_small_stack(move || parse(&source).is_ok()));
}

#[test]
fn height_counts_nodes_on_the_longest_path_and_stops_at_the_cap() {
    let ast = parse("{ r0 = (1 + 2) * 3; }").expect("parses").remove(0);
    // Brane, Assignment, `*`, `+`, a literal.
    assert_eq!(ast.height_up_to(100), 5);
    assert_eq!(ast.height_up_to(3), 4, "stops one past the cap");
    assert_eq!(Astn::IntLit(1).height_up_to(0), 1);
}

// ── No program in the repository is refused ─────────────────────────────────────────────────────────

fn foo_files(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            foo_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "foo") {
            found.push(path);
        }
    }
}

/// Parses every `.foo` under the corpus roots on a big stack; returns (files parsed, deepest nesting,
/// tallest tree, files refused by a nesting limit). Files that do not parse for any other reason (docs
/// snippets, deliberate syntax-error cases) are not counted. The pinned defects are the deliberately
/// too-deep programs: they are refused, as they must be.
fn measure_corpus() -> (usize, usize, usize, Vec<String>) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for sub in [
        "foolish-ubca2/einmo_suite/input",
        "docs",
        "future_exercise_inputs",
        "system",
        "test-resources",
    ] {
        foo_files(&root.join(sub), &mut files);
    }
    std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            let (mut parsed, mut deepest, mut tallest, mut refused) = (0, 0, 0, Vec::new());
            for path in files {
                let Ok(source) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let (result, depth) = crate::parser::parse_measuring(&source);
                match result {
                    Ok(asts) => {
                        parsed += 1;
                        deepest = deepest.max(depth);
                        tallest =
                            tallest.max(asts.iter().map(|a| a.height_up_to(10_000)).max().unwrap_or(0));
                    }
                    Err(e) if e.to_string().contains("nesting too deep") => {
                        refused.push(path.display().to_string())
                    }
                    Err(_) => {}
                }
            }
            (parsed, deepest, tallest, refused)
        })
        .expect("thread spawns")
        .join()
        .expect("no panic")
}

#[test]
fn no_program_in_the_repository_is_refused_and_the_limits_leave_a_wide_margin() {
    let (parsed, deepest, tallest, refused) = measure_corpus();
    eprintln!("corpus: {parsed} files parsed, deepest nesting {deepest}, tallest tree {tallest}");
    assert!(parsed > 100, "the corpus must be found ({parsed} files)");
    let unexpected: Vec<_> = refused.iter().filter(|f| !f.contains("_native_stack")).collect();
    assert!(
        unexpected.is_empty(),
        "refused by the nesting limit: {unexpected:?}"
    );
    assert_eq!(
        refused.len(),
        2,
        "the two pinned P1/P2 defect programs are refused: {refused:?}"
    );
    // FOOP-37 §11: each limit is at least four times what the repository's programs reach.
    assert!(
        4 * deepest <= MAX_NESTING,
        "deepest nesting {deepest} against limit {MAX_NESTING}"
    );
    assert!(
        4 * tallest <= MAX_TREE_HEIGHT,
        "tallest tree {tallest} against limit {MAX_TREE_HEIGHT}"
    );
}
