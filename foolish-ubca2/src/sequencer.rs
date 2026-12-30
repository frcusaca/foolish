//! Foolish and detailed rendering for ubca2's arena FIR (FOOP-36 §1).

use foolish_core::fir::Nyes;

use crate::fvm_storage::{
    ANON_STMT_NAME, ConcatProvenance, ConcatRenderingAid, FVMStorage, FirCursor, FirPointer, FirSpec,
    StayMarker,
};
use crate::nyes_ext::NyesExt;

const LINE_BUDGET: usize = 108;
const BODY_INDENT: usize = 2;
const NK_REASON_LIMIT: usize = 60;

/// Selects how an arena FIR is rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SequenceMode {
    /// Valid Foolish source with evaluator state confined to comments.
    #[default]
    Foolish,
    /// The legacy FIR-internal rendering used for detailed debugging.
    Detailed,
}

/// Which evaluator findings the sequencer announces in `!!` comments.
///
/// One switch per warning kind (FOOP-36 §4.1.1). The conventional default
/// warns about what is **abnormal or unknowable** and stays quiet about what
/// is **ordinary**:
///
/// | Warning | Default | Why |
/// |---|---|---|
/// | [`Self::warn_nk`] (non-brane) | **on** | `1/0` is unknowable; the reader must be told |
/// | [`Self::warn_brane_nk`] | off | a brane's NK is a rollup its member lines already explain (§4.0, §5.2) |
/// | [`Self::warn_woconstanic`] | off | ordinary: dependencies settled without a value |
/// | [`Self::warn_econstanic`] | off | ordinary: an unanchored miss, which may yet recoordinate |
/// | [`Self::warn_braning`] | **on** | abnormal — sequencing normally runs on settled FIR (§5.3) |
/// | [`Self::warn_iteration_excess`] | **on** | the step cap fired; nothing else in the output says so |
///
/// PREMBRYONIC and EMBRYONIC follow `warn_braning`: like it, they mean
/// evaluation has not finished, which is the abnormal case worth flagging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceWarnings {
    /// Annotate an NK expression whose result is NOT a brane — `1/0`, an
    /// anchored miss — with `!! NK: <reason>`.
    pub warn_nk: bool,
    /// Annotate a brane that is itself NK. Off by default: the state is a
    /// rollup of the members, each of which carries its own annotation on its
    /// own line, so repeating it on the opening brace is an echo (§4.0).
    pub warn_brane_nk: bool,
    /// Annotate WOCONSTANIC. Off by default — an ordinary outcome.
    pub warn_woconstanic: bool,
    /// Annotate ECONSTANIC. Off by default — an unanchored miss is routine,
    /// and FOOP-23 says it may still gain a value by recoordination.
    pub warn_econstanic: bool,
    /// Annotate a pre-constanic node (BRANING, and likewise PREMBRYONIC / EMBRYONIC). On by default:
    /// reaching the sequencer unsettled is abnormal and the reader would want to know (§5.3).
    pub warn_braning: bool,
    /// Annotate a direct alarm on a node — chiefly the step cap's `step budget exhausted`, which is set only
    /// on the composed root and which no member line carries. On by default.
    pub warn_iteration_excess: bool,
}

impl Default for SequenceWarnings {
    fn default() -> Self {
        Self {
            warn_nk: true,
            warn_brane_nk: false,
            warn_woconstanic: false,
            warn_econstanic: false,
            warn_braning: true,
            warn_iteration_excess: true,
        }
    }
}

impl SequenceWarnings {
    /// Every warning off — the pure pretty-printer setting.
    #[must_use]
    pub fn silent() -> Self {
        Self {
            warn_nk: false,
            warn_brane_nk: false,
            warn_woconstanic: false,
            warn_econstanic: false,
            warn_braning: false,
            warn_iteration_excess: false,
        }
    }

    /// Every warning on — the debugging setting, which shows the ordinary states the default hides.
    #[must_use]
    pub fn verbose() -> Self {
        Self {
            warn_nk: true,
            warn_brane_nk: true,
            warn_woconstanic: true,
            warn_econstanic: true,
            warn_braning: true,
            warn_iteration_excess: true,
        }
    }
}

/// Configures Foolish sequencing without changing evaluator state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceOptions {
    pub mode: SequenceMode,
    /// Soft maximum line width. Atoms and trailing annotations are not split.
    pub width: usize,
    /// Which evaluator findings are announced in `!!` comments.
    pub warnings: SequenceWarnings,
    /// Overrides every warning in [`Self::warnings`]: when true, the sequencer emits no `!!` comment of its
    /// own at all. Named "sequencing comments" to distinguish this renderer's own annotations from any
    /// comment the sequencer may in future echo through from source rather than generate itself.
    pub suppress_sequencing_comments: bool,
}

impl Default for SequenceOptions {
    fn default() -> Self {
        Self {
            mode: SequenceMode::Foolish,
            width: LINE_BUDGET,
            warnings: SequenceWarnings::default(),
            suppress_sequencing_comments: false,
        }
    }
}

/// Renders ubca2's arena FIR.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ubca2Sequencer;

impl Ubca2Sequencer {
    /// Formats one arena FIR in the selected mode.
    #[must_use]
    pub fn format(storage: &FVMStorage, fir: FirPointer, mode: SequenceMode) -> String {
        let options = SequenceOptions {
            mode,
            ..SequenceOptions::default()
        };
        Self::format_with(storage, fir, &options)
    }

    /// Formats one arena FIR with explicit sequencing options.
    #[must_use]
    pub fn format_with(storage: &FVMStorage, fir: FirPointer, options: &SequenceOptions) -> String {
        match options.mode {
            SequenceMode::Foolish => Renderer::new(storage, options).render(fir),
            SequenceMode::Detailed => Self::format_detailed(storage, fir),
        }
    }

    fn format_detailed(storage: &FVMStorage, fir: FirPointer) -> String {
        let mut out = String::new();
        let mut visited = std::collections::HashMap::new();
        DetailedRenderer::new(storage).render_node(FirCursor::new(fir, storage), 0, &mut visited, &mut out);
        out
    }
}

/// The arena-native `Detailed` renderer (§3.2 of FOOP-86) — a FIR-internal dump read directly from
/// `FVMStorage`/`FirSpec`/`FirCursor`, replacing the old delegation through `proto_to_core_fir` +
/// `foolish_core::FirSequencer`. Unlike `Foolish` mode, this is not meant to re-parse: it exists to show a
/// Foolisher (or another agent) exactly what the evaluator currently holds for one FIR node, including
/// fields `proto_to_core_fir` never carried across — a search's direction and contexting chief among them
/// (§1.2).
struct DetailedRenderer<'a> {
    storage: &'a FVMStorage,
}

/// A `FirPointer` reached more than once during one dump is labelled with the first `#N` it was assigned; a
/// later reach prints a short back- reference instead of re-expanding the subtree.
type VisitLabels = std::collections::HashMap<FirPointer, usize>;

impl<'a> DetailedRenderer<'a> {
    fn new(storage: &'a FVMStorage) -> Self {
        Self { storage }
    }

    /// A settled arena is a DAG, not always a tree: a search's `FoolRef` (referent) and a `Concatenation`'s
    /// `ubc_children` helper can each be reached from more than one parent, and a pre-constanic, still-
    /// stepping program may hold a genuine pointer CYCLE (a self- referential brane like `f1 = { f1 }` is
    /// exactly what exceeding the step budget looks like in the arena). Walking either shape as if
    /// it were a tree re-expands a shared subtree once per path to it — exponential blowup on a DAG,
    /// infinite on a true cycle. `render_node` therefore labels every pointer the first time it is reached
    /// (`#N`) and, on any later reach — sibling-shared OR a genuine ancestor cycle, the distinction does
    /// not matter for finiteness — prints a short back-reference instead of recursing again.
    fn render_node(
        &self,
        cursor: FirCursor<'_>,
        depth: usize,
        visited: &mut VisitLabels,
        out: &mut String,
    ) {
        let indent = "  ".repeat(depth);
        let ptr = cursor.ptr();

        if let Some(&label) = visited.get(&ptr) {
            out.push_str(&indent);
            out.push_str(&self.spec_summary(cursor.node()));
            out.push_str(&format!(" <SEE #{label}>\n"));
            return;
        }
        let label = visited.len();
        visited.insert(ptr, label);

        let nyes = cursor.get_nyes();
        out.push_str(&indent);
        out.push_str(&format!("#{label} "));
        out.push_str(&self.spec_summary(cursor.node()));
        out.push_str(&format!(" [{nyes}]\n"));

        let ubc = cursor.ubc_children();
        let foolish = cursor.foolish_children();
        if !ubc.is_empty() {
            out.push_str(&indent);
            out.push_str("  ubc_children:\n");
            for &child in ubc {
                self.render_node(FirCursor::new(child, self.storage), depth + 2, visited, out);
            }
        }
        if !foolish.is_empty() {
            out.push_str(&indent);
            out.push_str("  foolish_children:\n");
            for &child in foolish {
                self.render_node(FirCursor::new(child, self.storage), depth + 2, visited, out);
            }
        }
    }

    /// One line describing a node's `FirSpec` variant and its own kind-specific fields (§3.2's required
    /// floor: pattern/anchored/ forward/is_value_search/contexted for searches; op and operand order — via
    /// child order, already shown by the tree walk — for operators; name and line number for statements).
    fn spec_summary(&self, spec: &FirSpec) -> String {
        match spec {
            FirSpec::IndepInt { value } => format!("IndepInt(value={value})"),
            FirSpec::Nk { reason } => format!("Nk(reason={reason:?})"),
            FirSpec::Operator { op } => format!("Operator(op={op:?})"),
            FirSpec::Statement {
                identifier,
                line_number,
            } => format!(
                "Statement(name={:?}, line={line_number})",
                identifier.searchable_name()
            ),
            FirSpec::Brane { .. } => "Brane".to_string(),
            FirSpec::Search {
                pattern,
                anchored,
                forward,
                is_value_search,
                contexted,
                ..
            } => format!(
                "Search(pattern={pattern:?}, anchored={anchored}, forward={forward}, \
                 is_value_search={is_value_search}, contexted={contexted})"
            ),
            FirSpec::Index {
                offset,
                anchored,
                contexted,
                edge,
                ..
            } => format!("Index(offset={offset}, anchored={anchored}, contexted={contexted}, edge={edge})"),
            FirSpec::FoolRef { .. } => "FoolRef".to_string(),
            FirSpec::StayFoolish => "StayFoolish".to_string(),
            FirSpec::StayFullyFoolish => "StayFullyFoolish".to_string(),
            FirSpec::UnstayFoolish => "UnstayFoolish".to_string(),
            FirSpec::ConcatHelper => "ConcatHelper".to_string(),
            FirSpec::Concatenation { provenance, .. } => format!("Concatenation({provenance:?})"),
            FirSpec::Creation => "Creation".to_string(),
            FirSpec::Comparison { op } => format!("Comparison(op={op:?})"),
        }
    }
}

/// How a process — a FIR that computes a value — is written by [`Renderer`]: see
/// [`Renderer::process_form`].
enum ProcessForm {
    /// Collapsed to the value it reached.
    Value(FirPointer),
    /// Kept as its written expression.
    Written,
    /// Kept as its written expression because the creation it reached has a name that means a different
    /// creation at this site (FOOP-36 §N4.b); the line is annotated to say so.
    WrittenOutOfContext,
}

/// The parser level at which an expression is WRITTEN, loosest first — the ladder of `foolish-parser`'s
/// `parse_concat_level` → `parse_add_expr` → `parse_mul_expr` → `parse_unary_expr` →
/// `parse_postfix_expr`. An expression standing where the parser expects a tighter level than its own must
/// be parenthesized.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum WrittenLevel {
    /// Juxtaposition and the backtick chain.
    Concatenation,
    /// Binary `+` and `-`, left-associative.
    Additive,
    /// Binary `*` and `/`, left-associative.
    Multiplicative,
    /// A prefix operator applied to one postfix expression. A negative integer is written this way.
    Prefix,
    /// A primary with any run of search suffixes.
    Postfix,
}

struct Renderer<'a> {
    storage: &'a FVMStorage,
    options: &'a SequenceOptions,
}

impl<'a> Renderer<'a> {
    fn new(storage: &'a FVMStorage, options: &'a SequenceOptions) -> Self {
        Self { storage, options }
    }

    fn render(&self, fir: FirPointer) -> String {
        self.render_expr(fir, self.options.width, None, true).join("\n")
    }

    fn render_expr(
        &self,
        fir: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
        annotate: bool,
    ) -> Vec<String> {
        let cursor = FirCursor::new(fir, self.storage);
        let mut lines = match cursor.node() {
            FirSpec::IndepInt { value } => vec![value.to_string()],
            FirSpec::Nk { .. } => vec!["???".to_string()],
            FirSpec::Creation => vec![
                cursor
                    .as_creation_display_name(current_stmt)
                    .unwrap_or_else(|| "⬤".to_string()),
            ],
            FirSpec::Operator { op } => {
                self.render_process_or_result(fir, width, current_stmt, |renderer| {
                    renderer.render_operator(fir, op, width, current_stmt)
                })
            }
            FirSpec::Comparison { .. } => {
                self.render_process_or_result(fir, width, current_stmt, |renderer| {
                    renderer.render_operator(fir, cursor.as_op_name().unwrap_or("?"), width, current_stmt)
                })
            }
            FirSpec::Statement { .. } => self.render_statement(fir, width, true),
            FirSpec::Brane { .. } | FirSpec::ConcatHelper => self.render_brane(fir, width, current_stmt),
            FirSpec::Search { .. } => self.render_process_or_result(fir, width, current_stmt, |renderer| {
                renderer.render_search(fir, width, current_stmt)
            }),
            FirSpec::Index { .. } => self.render_process_or_result(fir, width, current_stmt, |renderer| {
                renderer.render_index(fir, width, current_stmt)
            }),
            FirSpec::FoolRef { referent } => self.render_expr(*referent, width, current_stmt, false),
            FirSpec::StayFoolish => self.render_stay(fir, width, current_stmt, 1),
            FirSpec::StayFullyFoolish => self.render_stay(fir, width, current_stmt, 2),
            // A UFM that reached a value renders as that value — it was consumed producing it (FOOP-26 §3).
            // One that has not concluded renders as written, like every other process, so that what is
            // printed still parses back to the program (FOOP-37 Part V).
            FirSpec::UnstayFoolish => self.render_process_or_result(fir, width, current_stmt, |renderer| {
                renderer.render_stay(fir, width, current_stmt, 3)
            }),
            FirSpec::Concatenation {
                provenance,
                rendering_aid,
            } => self.render_concatenation(fir, width, current_stmt, *provenance, rendering_aid),
        };

        if annotate {
            self.annotate(fir, &mut lines);
            self.prepend_alarm_line(fir, &mut lines);
        }
        lines
    }

    /// Puts a DIRECT alarm (the step cap's `step budget exhausted`) on its own line ABOVE the
    /// construct it belongs to, rather than trailing its opening brace.
    ///
    /// It is a whole-program finding — evaluation did not finish — not a
    /// remark about the `{` it would otherwise share a line with, and §4.2's
    /// own rule for a full-line `!!` comment is that it marks the code BELOW
    /// it. The alarm is set only on the composed root, so in practice this
    /// prepends one line to the whole output.
    ///
    /// Lives here rather than in [`Self::annotate`] because only this level
    /// owns the `Vec` and may grow it; `annotate` may edit existing lines.
    fn prepend_alarm_line(&self, fir: FirPointer, lines: &mut Vec<String>) {
        if !self.options.warnings.warn_iteration_excess {
            return;
        }
        let Some(reason) = self.storage.alarm_reason(fir) else {
            return;
        };
        // ONLY the step-cap alarm gets the banner treatment, and only on a BRANE. Other alarms (e.g. a
        // value search's `VALUE-SEARCH-UNSUPPORTED-PATTERN`) sit on ordinary expression nodes
        // mid-statement, where injecting a full-line comment above the node splits the statement in two and
        // does not re-parse — caught by the corpus-wide Property 1 check on
        // `foop/23/value_search_pattern_error`, which rendered `bad = !! … !!` with the expression stranded
        // on the next line. Those keep the ordinary trailing-comment form via `annotate`.
        if banner_for(reason).is_none()
            || !matches!(
                FirCursor::new(fir, self.storage).node(),
                FirSpec::Brane { .. } | FirSpec::ConcatHelper
            )
        {
            return;
        }
        let indent: String = lines
            .first()
            .map(|first| {
                first
                    .chars()
                    .take_while(|c| c.is_whitespace())
                    .collect::<String>()
            })
            .unwrap_or_default();
        // Spelled for a human reader rather than as the raw alarm string. The step cap's reason is
        // `step budget exhausted`; what that MEANS to a reader is that this brane never finished.
        // Bracketed `!!` on both ends so it reads as a banner over the program, not a trailing remark.
        let message = match banner_for(reason) {
            Some(banner) => banner.to_string(),
            None => format!("!! {} !!", sanitize_reason(reason)),
        };
        lines.insert(0, format!("{indent}{message}"));
    }

    fn render_process_or_result<F>(
        &self,
        fir: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
        written: F,
    ) -> Vec<String>
    where
        F: FnOnce(&Self) -> Vec<String>,
    {
        match self.process_form(fir, current_stmt) {
            ProcessForm::Value(value) => self.render_expr(value, width, current_stmt, false),
            ProcessForm::Written => written(self),
            ProcessForm::WrittenOutOfContext => {
                // A reverted line is owed the REASON it kept its written form while its neighbours
                // collapsed to values; without it the reversion reads as the sequencer simply failing to
                // resolve the expression. Only the out-of-context case gets the comment — an unnamed
                // creation has no name to be out of context, and every one would otherwise be annotated.
                let mut lines = written(self);
                if !self.options.suppress_sequencing_comments
                    && let Some(first) = lines.first_mut()
                {
                    first.push_str(
                        "  !! This is Foolish because of out-of-context \
                         Creation Postulation application",
                    );
                }
                lines
            }
        }
    }

    /// Decides whether a process (an operator, comparison, search or index) is written as the value it
    /// reached or as its own expression.
    ///
    /// Kept apart from the rendering so that [`Self::is_written_below_suffix_precedence`] asks the SAME
    /// question the renderer answers, rather than keeping a second copy of the rule that could drift.
    fn process_form(&self, fir: FirPointer, current_stmt: Option<FirPointer>) -> ProcessForm {
        let cursor = FirCursor::new(fir, self.storage);
        // A node that ITSELF settled NK while its RESULT stayed CONCLUSIVE
        // reverts to its written form. This is the FOOP-86 §6.2 route-3 shape:
        // the search FOUND its target (so `[0]` is a perfectly good value),
        // but coordinating that brane into this context failed, so the SEARCH
        // is NK while its result is not.
        //
        // The test below reads the RESULT's state, never the node's, which is
        // right for every ordinary case — a rollup NK (`f = #-1` finding a
        // brane that is itself NK) has an NK result, and §5.2's brane
        // exception deliberately renders it. Route 3 is the one case where the
        // two disagree, and that disagreement is exactly the signal: a
        // conclusive result under an NK node means the node failed for a
        // reason of its own, so its value is not the thing to print.
        //
        // Checked HERE rather than by mutating `ubc_children` to hide the found value from the test
        // below: `[0]` is the true record of what the search found, and `[0]`/`[1]` is the FoolRefFir
        // two-child invariant that `&`-searches and result chains read.
        if self.storage.get_nyes(fir) == Nyes::Nk
            && cursor
                .ubc_children()
                .first()
                .is_some_and(|&r| self.storage.get_nyes(r).is_conclusive())
        {
            return ProcessForm::Written;
        }
        if let Some(&result) = cursor.ubc_children().first() {
            let result_nyes = self.storage.get_nyes(result);
            // The ordinary rule (§3): a CONCLUSIVE result renders as its
            // value; anything else reverts to the written expression.
            //
            // The brane exception (§5.2): when the result is a BRANE, render the brane even though
            // it is NK or BRANING.
            // Such a state on a brane is a ROLLUP — the brane is NK because
            // something INSIDE it is (e.g. `{c = #-1; d = 2; e = 2}`, NK only
            // on account of `c`) — so reverting the whole statement to `#-1`
            // would hide a structure the search genuinely found AND the
            // members that did resolve. Rendering the brane instead leaves
            // every member in its own correct state: the unresolved ones stay
            // as their original searches, the resolved ones show values. That
            // is also what makes the output right to re-read elsewhere — the
            // unresolved members are still searches, free to resolve in the
            // new context, which is exactly what recoordination promises.
            //
            // Reverting remains right for a SCALAR NK like `1/0`, whose
            // written form IS the information; it is wrong for a brane, whose
            // contents are.
            let renders_as_brane = matches!(
                FirCursor::new(result.value(self.storage), self.storage).node(),
                FirSpec::Brane { .. }
            );
            // NK only — deliberately NOT extended to BRANING. A BRANING brane is still
            // mid-evaluation and may be SELF-REFERENTIAL, so rendering it unrolls the recursion:
            // `{f1 = { f1 }; stuck = f1;}` expands ~32 levels of nested braces before the step cap
            // stops it. An NK brane is safe precisely because it has settled — its contents are fixed
            // and finite. A BRANING result therefore still REVERTS to its written form; the reader is
            // alarmed to it by the `!! BRANING` annotation instead (see `annotate`).
            // §N4.a: a creation value with NO null-characterized name must
            // NOT collapse to `⬤`. `⬤` is a creation EXPRESSION — re-parsing
            // it makes a BRAND-NEW creation, so a reference would become a
            // fresh creation and one shared creation would become two,
            // violating §2's Property 3 (the rendering must MEAN what the
            // input meant). A creation WITH a name renders that name and is
            // fine; only the nameless case reverts to the written search.
            //
            // This is §3's own predicate applied once more: there is no
            // renderable value here, so the reader gets the written form and
            // the next compiler re-derives the SAME creation by re-running
            // the expression. Reverted lines are annotated (see `annotate`)
            // so a reader is told WHY a value did not collapse.
            //
            // §N4.b: having a name is not enough — that name must also be IN CONTEXT at THIS site
            // and mean THIS creation. An original name is not unique across branes. In
            // `{A = {'a = ⬤; l = 10;}; B = {'a = ⬤; r = A~=10&#-1;};}` the
            // search reaches A's `'a`, but B has an `'a` of its own, so a
            // bare `'a` here re-resolves to B's — a DIFFERENT creation node.
            // The output parses and round-trips stably while pointing at the
            // wrong object: Property 1 and 2 hold, Property 3 does not.
            //
            // The test is a real search, `?<name>=<this creation>`, run on
            // the search engine itself (`SearchPredicate::NameValue`, whose
            // value gate reduces to arena identity for creations) — not a
            // hand-rolled walk. No `Search` FIR is built and nothing is
            // mutated; the scan takes `&FVMStorage`, which is what lets a
            // read-only sequencer ask a genuine search question.
            // `None` = no usable name; `Some(true)` = the creation HAS a
            // null-characterized name but it is out of context here. The two
            // are annotated differently: only the latter is a postulation
            // problem, and saying so on a merely-unnamed creation would
            // mislead.
            let unusable_creation_name: Option<bool> = {
                let value_ptr = result.value(self.storage);
                let value = FirCursor::new(value_ptr, self.storage);
                if matches!(value.node(), FirSpec::Creation) {
                    match (value.as_creation_display_name(current_stmt), current_stmt) {
                        (Some(name), Some(stmt)) => {
                            if crate::fvm_storage::search_name_finds_this_creation(
                                self.storage,
                                stmt,
                                &name,
                                value_ptr,
                            ) {
                                None
                            } else {
                                Some(true)
                            }
                        }
                        _ => Some(false),
                    }
                } else {
                    None
                }
            };
            if unusable_creation_name.is_none()
                && (result_nyes.is_conclusive() || (result_nyes == Nyes::Nk && renders_as_brane))
            {
                return ProcessForm::Value(result.value(self.storage));
            }
            if unusable_creation_name == Some(true) {
                return ProcessForm::WrittenOutOfContext;
            }
        }
        ProcessForm::Written
    }

    fn render_operator(
        &self,
        fir: FirPointer,
        op: &str,
        width: usize,
        current_stmt: Option<FirPointer>,
    ) -> Vec<String> {
        let cursor = FirCursor::new(fir, self.storage);
        let own = self.written_operator_level(fir);
        // `loosest_bare` is the loosest level this operand may be written at with no parentheses.
        let operand = |child: FirPointer, loosest_bare: WrittenLevel| {
            let written = self.render_inline(child, width, current_stmt);
            if self.operand_level(child, current_stmt) < loosest_bare {
                format!("({written})")
            } else {
                written
            }
        };
        let text = match (cursor.foolish_children(), own) {
            (&[only], _) => format!("{op}{}", operand(only, WrittenLevel::Postfix)),
            // Left-associative: an operand of the operator's own level is read back on the LEFT without
            // help (`a - b - c` is `(a - b) - c`), but on the right it needs its parentheses.
            (&[left, right], WrittenLevel::Additive) => format!(
                "{} {op} {}",
                operand(left, WrittenLevel::Additive),
                operand(right, WrittenLevel::Multiplicative)
            ),
            (&[left, right], WrittenLevel::Multiplicative) => format!(
                "{} {op} {}",
                operand(left, WrittenLevel::Multiplicative),
                operand(right, WrittenLevel::Prefix)
            ),
            // A comparison is not an operator of the grammar: it is built only inside the system brane and
            // is written as the juxtaposition it stands for there, with nothing to group.
            (operands, _) => operands
                .iter()
                .map(|&child| self.render_inline(child, width, current_stmt))
                .collect::<Vec<_>>()
                .join(&format!(" {op} ")),
        };
        vec![text]
    }

    fn render_search(
        &self,
        fir: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
    ) -> Vec<String> {
        let cursor = FirCursor::new(fir, self.storage);
        let FirSpec::Search {
            pattern,
            anchored,
            forward,
            is_value_search,
            contexted,
            by_ref,
        } = cursor.node()
        else {
            unreachable!()
        };
        let children = cursor.foolish_children();
        let anchor = anchored.then(|| self.render_search_anchor(children[0], width, current_stmt));
        let marker = if *forward { "~" } else { "?" };
        let context = if *contexted { "&" } else { "" };

        let query = if *is_value_search {
            let value_index = usize::from(*anchored);
            let value = children
                .get(value_index)
                .map(|&child| self.render_value_pattern(child, width, current_stmt))
                .unwrap_or_else(|| "???".to_string());
            // A combined name-and-value search (`a~tmp_.*=10`) is an ATOMIC CONJUNCTIVE operator —
            // AGENTS.md §Searches: the name gate and value gate are tested TOGETHER on each candidate — so
            // dropping the name half does not merely lose detail, it renders a DIFFERENT search.
            // `canonical_name_pattern` returns None for a pattern with regexp metacharacters, and this used
            // to `.unwrap_or_default()` that None into an empty string, silently turning `a~tmp_.*=10` into
            // `a~=10`. Fall back to the stored pattern instead; only a genuinely absent name (a pure value
            // search, whose pattern is the empty-matching default) renders with no name at all.
            let name = canonical_name_pattern(pattern)
                .map(str::to_string)
                .unwrap_or_else(|| {
                    let unwrapped = pattern
                        .strip_prefix('^')
                        .and_then(|inner| inner.strip_suffix('$'))
                        .unwrap_or(pattern);
                    // `.*` (or an empty pattern) is the "no name gate" form a pure value search stores;
                    // anything else is a real name pattern the reader needs to see.
                    if unwrapped.is_empty() || unwrapped == ".*" {
                        String::new()
                    } else {
                        unwrapped.to_string()
                    }
                });
            format!("{context}{marker}{name}={value}")
        } else if let Some(name) = canonical_name_pattern(pattern) {
            if *anchored {
                // FUTURE (deferred — FOOP-36 §4.3.4): an anchored BACKWARD name search with a regexp-free
                // pattern could render in the DOT form (`b.x`, chaining as `a = b.c.d.e.f.g`) instead of
                // `b?x`. It is safe — `Astn::DotSearch` lowers to byte-identical FIR.
                format!("{context}{marker}{name}")
            } else {
                name.to_string()
            }
        } else {
            // FOOP-75 §6.1 (current, unimplemented §6.2): the parser's `parse_regexp_pattern` absorbs a
            // parenthesized run VERBATIM, parens included, into `pattern` itself — `B~(x)` stores pattern
            // `"(x)"`, not `"x"`. So a pattern that already reads as parenthesized must be written back
            // exactly as stored; wrapping it in another layer (`?((ho))`) is not disambiguation, it is a
            // literal extra `(`/`)` pair the parser then reads as PART OF the pattern text, which is never
            // what was evaluated (verified: `hw?(ho)` renders back as `hw?((ho))`, which fails to parse —
            // "expected primary expression, found RParen" — because the outer `?(` opens a paren run whose
            // matching `)` is consumed mid-pattern, leaving a stray `)` behind).
            let wrapped = pattern.starts_with('(') && pattern.ends_with(')');
            if wrapped {
                format!("{context}{marker}{pattern}")
            } else {
                format!("{context}{marker}({pattern})")
            }
        };

        let written = match anchor {
            Some(anchor) => format!("{anchor}{query}"),
            None => query,
        };
        // FOOP-37 §18: there is no `@` node, so each by-reference search is written with its own `@`.
        vec![if *by_ref { format!("@{written}") } else { written }]
    }

    fn render_index(&self, fir: FirPointer, width: usize, current_stmt: Option<FirPointer>) -> Vec<String> {
        let cursor = FirCursor::new(fir, self.storage);
        let FirSpec::Index {
            offset,
            anchored,
            contexted,
            by_ref,
            edge,
        } = cursor.node()
        else {
            unreachable!()
        };
        // A contexted `&#0` / `&#-1` is relative to its anchor and is not `&^` / `&$`; only the edge is.
        let marker = match (*anchored, *offset) {
            (true, 0) if *edge || !*contexted => "^".to_string(),
            (true, -1) if *edge || !*contexted => "$".to_string(),
            _ => format!("#{offset}"),
        };
        let context = if *contexted { "&" } else { "" };
        if *anchored {
            let anchor = cursor
                .foolish_children()
                .first()
                .map(|&child| self.render_search_anchor(child, width, current_stmt))
                .unwrap_or_else(|| "???".to_string());
            vec![format!("{anchor}{context}{marker}")]
        } else {
            let written = format!("{context}{marker}");
            vec![if *by_ref { format!("@{written}") } else { written }]
        }
    }

    /// Renders the anchor of an anchored search or index, parenthesized when the suffix would otherwise
    /// attach to only its last operand.
    ///
    /// The attached spelling (`name =$ anchor`) deliberately does not come through here: the parser replays
    /// that suffix against the WHOLE right-hand side (FOOP-75 §2), so its anchor needs no grouping.
    fn render_search_anchor(
        &self,
        anchor: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
    ) -> String {
        let written = self.render_written_operand_inline(anchor, width, current_stmt);
        if self.is_written_below_suffix_precedence(anchor, current_stmt) {
            format!("({written})")
        } else {
            written
        }
    }

    /// Whether `fir` is WRITTEN as an expression that binds looser than a search suffix, so that it means
    /// something else unless parenthesized when it anchors one.
    ///
    /// The parser applies a suffix run (`.x` `?x` `~x` `#N` `^` `$`, their value-search and `&` forms) to
    /// one PRIMARY (`foolish-parser`'s `parse_postfix_expr`), and every other level sits above that:
    /// juxtaposition, the backtick chain, and the binary and unary operators. So `{3; 4} a$` is
    /// `{3; 4} (a$)`, `p + q$` is `p + (q$)` and `-p$` is `-(p$)` — and `{…} a$ + 1` does not parse at
    /// all (`foop/37/u16_fibonacci`). Everything else the renderer writes is a primary or already a suffix
    /// run.
    ///
    /// The question is about the text that will be written, not the FIR kind: a merged concatenation is
    /// written as a brane and a conclusive operator as its value, and parenthesizing those would change
    /// renderings that are already right.
    fn is_written_below_suffix_precedence(
        &self,
        fir: FirPointer,
        current_stmt: Option<FirPointer>,
    ) -> bool {
        self.written_level(fir, current_stmt) < WrittenLevel::Postfix
    }

    /// The parser level at which `fir` will be WRITTEN.
    ///
    /// About the text, not the FIR kind: a merged concatenation is written as a brane and a conclusive
    /// operator as its value, and each is placed by what it became.
    fn written_level(&self, fir: FirPointer, current_stmt: Option<FirPointer>) -> WrittenLevel {
        match FirCursor::new(fir, self.storage).node() {
            FirSpec::Concatenation { .. } => {
                if self.concatenation_is_written_as_brane(fir) {
                    WrittenLevel::Postfix
                } else {
                    WrittenLevel::Concatenation
                }
            }
            FirSpec::Operator { .. } | FirSpec::Comparison { .. } => {
                match self.process_form(fir, current_stmt) {
                    ProcessForm::Value(value) => self.written_level(value, current_stmt),
                    ProcessForm::Written | ProcessForm::WrittenOutOfContext => {
                        self.written_operator_level(fir)
                    }
                }
            }
            // There is no negative literal: `-3` lexes as a unary minus applied to `3`.
            FirSpec::IndepInt { value } if *value < 0 => WrittenLevel::Prefix,
            FirSpec::FoolRef { referent } => self.written_level(*referent, current_stmt),
            // A search or index is placed here as its WRITTEN form, a suffix run or a primary, which is
            // how an anchor renders it (`render_written_operand`); [`Self::operand_level`] answers for
            // the places that let it collapse. The rest are primaries. None of these is a PRECEDENCE
            // problem, which is not the same as safe: a name search followed by a further suffix
            // (`(a?x)#7`, written `a?x#7`) or by an operator is still misread, because the parser's
            // `parse_regexp_pattern` reads on into the pattern text. That is FOOP-75 §6's pattern
            // limitation, a different fault from the one answered here, and it is left alone: signed
            // baselines already carry that spelling.
            FirSpec::IndepInt { .. }
            | FirSpec::Search { .. }
            | FirSpec::Index { .. }
            | FirSpec::Nk { .. }
            | FirSpec::Creation
            | FirSpec::Statement { .. }
            | FirSpec::Brane { .. }
            | FirSpec::ConcatHelper
            | FirSpec::StayFoolish
            | FirSpec::StayFullyFoolish
            | FirSpec::UnstayFoolish => WrittenLevel::Postfix,
        }
    }

    /// [`Self::written_level`] for an operand rendered through [`Self::render_inline`], where a search or
    /// index that reached a value is written as that value rather than as itself.
    fn operand_level(&self, fir: FirPointer, current_stmt: Option<FirPointer>) -> WrittenLevel {
        match FirCursor::new(fir, self.storage).node() {
            FirSpec::Search { .. } | FirSpec::Index { .. } => match self.process_form(fir, current_stmt) {
                ProcessForm::Value(value) => self.written_level(value, current_stmt),
                ProcessForm::Written | ProcessForm::WrittenOutOfContext => WrittenLevel::Postfix,
            },
            _ => self.written_level(fir, current_stmt),
        }
    }

    /// The level of an operator or comparison in its written form (`render_operator`).
    fn written_operator_level(&self, fir: FirPointer) -> WrittenLevel {
        let cursor = FirCursor::new(fir, self.storage);
        match (cursor.node(), cursor.foolish_children().len()) {
            (FirSpec::Operator { .. }, 1) => WrittenLevel::Prefix,
            (FirSpec::Operator { op }, 2) if matches!(op.as_str(), "*" | "/") => {
                WrittenLevel::Multiplicative
            }
            (FirSpec::Operator { op }, 2) if matches!(op.as_str(), "+" | "-") => WrittenLevel::Additive,
            // A comparison is written as a juxtaposition (`a 'lt b`); anything unrecognized is placed
            // loosest too, so that it is grouped rather than trusted.
            _ => WrittenLevel::Concatenation,
        }
    }

    /// Renders the value pattern of a value search, parenthesized unless the parser reads it whole.
    fn render_value_pattern(
        &self,
        pattern: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
    ) -> String {
        let written = self.render_inline(pattern, width, current_stmt);
        if self.is_written_as_bare_value_pattern(pattern, current_stmt) {
            written
        } else {
            format!("({written})")
        }
    }

    /// Whether `fir` is WRITTEN as something the parser reads, whole and unparenthesized, as the value
    /// pattern of a value search.
    ///
    /// A value pattern is arithmetic (`+ - * /`, unary `+ -`) over PRIMARIES (`foolish-parser`'s
    /// `parse_arith_expr`): no search suffix is read inside it, so one written after it belongs to the
    /// whole value search — `t~key={n; 2; 'lt}$&#1` is `((t~key={…})$)&#1` — and juxtaposition after
    /// it concatenates onto the search. Which written forms survive was settled by comparing the tree of
    /// each spelling with its parenthesized twin, not by reading the grammar alone; the forms that do
    /// are pinned by `foolish_value_search_pattern_gains_no_parentheses_it_does_not_need`.
    ///
    /// Like [`Self::is_written_below_suffix_precedence`], this is about the text that will be written:
    /// a pattern that collapsed to its value is judged as that value.
    fn is_written_as_bare_value_pattern(&self, fir: FirPointer, current_stmt: Option<FirPointer>) -> bool {
        let cursor = FirCursor::new(fir, self.storage);
        let collapsed = match cursor.node() {
            FirSpec::Operator { .. }
            | FirSpec::Comparison { .. }
            | FirSpec::Search { .. }
            | FirSpec::Index { .. } => match self.process_form(fir, current_stmt) {
                ProcessForm::Value(value) => Some(value),
                ProcessForm::Written | ProcessForm::WrittenOutOfContext => None,
            },
            _ => None,
        };
        if let Some(value) = collapsed {
            return self.is_written_as_bare_value_pattern(value, current_stmt);
        }
        match cursor.node() {
            FirSpec::IndepInt { .. }
            | FirSpec::Nk { .. }
            | FirSpec::Creation
            | FirSpec::Statement { .. }
            | FirSpec::Brane { .. }
            | FirSpec::ConcatHelper
            | FirSpec::StayFoolish
            | FirSpec::StayFullyFoolish
            | FirSpec::UnstayFoolish => true,
            FirSpec::FoolRef { referent } => self.is_written_as_bare_value_pattern(*referent, current_stmt),
            FirSpec::Concatenation { .. } => self.concatenation_is_written_as_brane(fir),
            // The unary `*` is an operator of ordinary expressions only; a value pattern has no such form.
            FirSpec::Operator { op } => {
                let operands = cursor.foolish_children();
                let arithmetic = match operands.len() {
                    1 => matches!(op.as_str(), "+" | "-"),
                    _ => matches!(op.as_str(), "+" | "-" | "*" | "/"),
                };
                arithmetic
                    && operands
                        .iter()
                        .all(|&operand| self.is_written_as_bare_value_pattern(operand, current_stmt))
            }
            FirSpec::Comparison { .. } => false,
            // An anchored search ends in a suffix. Of the unanchored ones, a bare name and a value search
            // are primaries; a regexp pattern (`?(…)`) reads on into whatever follows it.
            FirSpec::Search {
                pattern,
                anchored,
                is_value_search,
                ..
            } => !anchored && (*is_value_search || canonical_name_pattern(pattern).is_some()),
            FirSpec::Index { anchored, .. } => !anchored,
        }
    }

    /// Whether a concatenation has merged far enough to be written as the brane it became, rather than as
    /// the juxtaposition (or backtick chain) of its elements.
    fn concatenation_is_written_as_brane(&self, fir: FirPointer) -> bool {
        let nyes = self.storage.get_nyes(fir);
        nyes.is_constanic()
            && (!FirCursor::new(fir, self.storage).ubc_children().is_empty() || nyes.is_conclusive())
    }

    fn render_stay(
        &self,
        fir: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
        run: usize,
    ) -> Vec<String> {
        let cursor = FirCursor::new(fir, self.storage);
        let inner = cursor
            .foolish_children()
            .first()
            .map(|&child| self.render_written_operand_inline(child, width.saturating_sub(4), current_stmt))
            .unwrap_or_else(|| "???".to_string());
        // A `<`/`<<` wrapper must not let its content's own leading/trailing
        // `<`/`>` fuse with this wrapper's delimiter: the lexer greedily
        // pairs adjacent `<`/`>` characters two-at-a-time into `LtLt`/`GtGt`
        // tokens (`foolish-parser/src/lexer.rs`), left to right, so a run of
        // delimiter characters at a boundary mis-lexes whenever the pairing
        // does not land where THIS wrapper's own close is expected.
        //
        // Whether a given boundary is safe depends on the FULL run length at
        // that point in the fully-rendered string, not just on this call's
        // own `inner` and `close` — a boundary that looks even in isolation
        // (this wrapper's own trailing `>` count plus its own close) can
        // still mis-lex once an ENCLOSING wrapper's delimiter is appended
        // immediately afterward (verified by trying to narrow this check to
        // "only when the immediate run is odd": `b = <1 + <<b>> + <c>>` — the
        // outer SF's own boundary looked even considered alone, but the
        // enclosing statement's context still fused it). Determining safety
        // correctly would require the caller to know what follows, which
        // `render_stay` does not have. A single space unconditionally
        // whenever the content touches this wrapper's own delimiter
        // character is therefore the only reliably safe choice — it costs
        // a small amount of "clean output" in the (harmless) case where the
        // narrower check would also have been safe, in exchange for never
        // being wrong. `misc/concat_sf_f_more.foo`'s original source uses
        // exactly this separation (`<c> >`) for the same reason.
        // A content that ends in a name pattern (`h?b`, `h~b`) would take this wrapper's own `>` into the
        // pattern, so it is parenthesized.
        let inner = if ends_in_a_name_pattern(&inner) {
            format!("({inner})")
        } else {
            inner
        };
        let needs_space_after = inner.starts_with('<');
        let needs_space_before = inner.ends_with('>');
        let open = "<".repeat(run);
        let close = ">".repeat(run);
        let sep_after = if needs_space_after { " " } else { "" };
        let sep_before = if needs_space_before { " " } else { "" };
        vec![format!("{open}{sep_after}{inner}{sep_before}{close}")]
    }

    fn render_concatenation(
        &self,
        fir: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
        provenance: ConcatProvenance,
        rendering_aid: &ConcatRenderingAid,
    ) -> Vec<String> {
        let cursor = FirCursor::new(fir, self.storage);
        if self.concatenation_is_written_as_brane(fir) {
            return self.render_brane(fir, width, current_stmt);
        }

        let mut children: Vec<FirPointer> = cursor.foolish_children().to_vec();
        if provenance == ConcatProvenance::TailConcatenation {
            children.reverse();
        }
        // Juxtaposition needs a SPACE between elements, not an empty join.
        // Concatenation is written `A B C`, and the elements are frequently
        // bare identifiers: joining `f1` and `f2` with nothing produces the
        // single identifier `f1f2`, destroying an element. That is a MEANING
        // change the round-trip test cannot see, because the fused text
        // re-renders to itself stably — verified on
        // `misc/concat_sf_f_more`, where `o = f1 <f2> <<f3>>` rendered
        // `o = f1f2<<f3>>` and re-parsed with 2 concatenation children
        // instead of 3.
        //
        // Tail concatenation keeps its own `` ` `` separator, which already
        // separates the elements on its own.
        let separator = if provenance == ConcatProvenance::TailConcatenation {
            "`"
        } else {
            " "
        };
        vec![
            children
                .into_iter()
                .enumerate()
                .map(|(i, child)| {
                    let element = self.render_concat_element(child, width, current_stmt);
                    // Put back only the markers the source actually wrote (FOOP-36 N1):
                    // `build_concat_element` synthesizes a StayFoolish around a BARE element, so the FIR
                    // alone cannot tell `f2` from `<f2>`.
                    match rendering_aid.marker_at(i) {
                        Some(StayMarker::Sf) => format!("<{element}>"),
                        Some(StayMarker::Sff) => format!("<<{element}>>"),
                        None => element,
                    }
                })
                .collect::<Vec<_>>()
                .join(separator),
        ]
    }

    fn render_concat_element(
        &self,
        child: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
    ) -> String {
        // Render the element WITHOUT any SF/SFF wrapper: the caller puts the marker back from
        // `ConcatRenderingAid`, which is the only thing that knows whether the source actually wrote one.
        // Unwrapping just SF and letting SFF render its own marker would double-wrap the SFF case.
        let cursor = FirCursor::new(child, self.storage);
        if matches!(cursor.node(), FirSpec::StayFoolish | FirSpec::StayFullyFoolish) {
            return cursor
                .foolish_children()
                .first()
                .map(|&inner| self.render_written_operand_inline(inner, width, current_stmt))
                .unwrap_or_else(|| "???".to_string());
        }
        self.render_inline(child, width, current_stmt)
    }

    /// Renders `fir` and safely collapses it to ONE line, for use as an
    /// inline operand (an operator's operand, a search/index anchor, an SF
    /// wrapper's interior, a concatenation element).
    ///
    /// A naive `render_expr(..).join(" ")` is unsafe here: when `fir`
    /// renders to several lines (e.g. a brane too wide to inline, each
    /// member on its own line with its own `!!` annotation), joining those
    /// lines with plain spaces puts a `!!` comment — which the lexer reads
    /// to end-of-line — in the MIDDLE of the resulting single line, silently
    /// swallowing everything rendered after it (verified:
    /// `foop/33/boolean/comparison_non_integer.foo`'s `{1, {x=5;}, 'lt}$`
    /// anchor, whose inner statement's `!! NK: ...` annotation ate the
    /// closing `}` and the outer `;`). Each line's own annotation is
    /// dropped before joining — annotations are per-line commentary, never
    /// part of the written form an inline context needs.
    ///
    /// The brace tightening at the end matters more since §4.1.1 made the
    /// multi-line form universal: a brane's `{` and `}` are now ALWAYS on
    /// their own lines, so joining them with spaces would render every
    /// inline brane anchor as `{ 1; 2; 'True }` rather than `{1; 2; 'True}`.
    fn render_inline(&self, fir: FirPointer, width: usize, current_stmt: Option<FirPointer>) -> String {
        tighten_braces(
            &self
                .render_expr(fir, width, current_stmt, false)
                .into_iter()
                .map(|line| line.split("  !!").next().unwrap_or(&line).trim().to_string())
                .collect::<Vec<_>>()
                .join(" "),
        )
    }

    /// [`Self::render_inline`], routed through [`Self::render_written_operand`] so a Search/Index anchor
    /// keeps its written form rather than collapsing early to a conclusive result (the same distinction
    /// `render_written_operand` already draws for multi-line callers).
    fn render_written_operand_inline(
        &self,
        fir: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
    ) -> String {
        tighten_braces(
            &self
                .render_written_operand(fir, width, current_stmt)
                .into_iter()
                .map(|line| line.split("  !!").next().unwrap_or(&line).trim().to_string())
                .collect::<Vec<_>>()
                .join(" "),
        )
    }

    fn render_written_operand(
        &self,
        fir: FirPointer,
        width: usize,
        current_stmt: Option<FirPointer>,
    ) -> Vec<String> {
        match FirCursor::new(fir, self.storage).node() {
            FirSpec::Search { .. } => self.render_search(fir, width, current_stmt),
            FirSpec::Index { .. } => self.render_index(fir, width, current_stmt),
            _ => self.render_expr(fir, width, current_stmt, false),
        }
    }

    fn render_brane(
        &self,
        fir: FirPointer,
        width: usize,
        _current_stmt: Option<FirPointer>,
    ) -> Vec<String> {
        let cursor = FirCursor::new(fir, self.storage);
        let count = cursor.stmt_count().unwrap_or(0);
        let chars = cursor
            .as_brane_characterizations()
            .iter()
            .map(|component| format!("{component}'"))
            .collect::<String>();
        if count == 0 {
            return vec![format!("{chars}{{}}")];
        }

        // FOOP-86 §6.5a — an unsteppable statement halted this brane. The cause is the statement that gave
        // a null-characterized name a meaning it cannot have here; everything strictly after it went
        // unstepped. `unsteppable_at` is the index of the FIRST unsteppable statement (the one after the
        // cause), which carries the annotation; the full-line comment marks the remainder below it.
        let stmt_ptrs: Vec<FirPointer> = (0..count).filter_map(|i| cursor.stmt_at(i)).collect();
        let unsteppable_at = self.storage.unsteppable_cause(fir).and_then(|cause| {
            stmt_ptrs
                .iter()
                .position(|&s| s == cause)
                .map(|i| i + 1)
                .filter(|&i| i < stmt_ptrs.len())
        });

        let statements: Vec<Vec<String>> = stmt_ptrs
            .iter()
            .enumerate()
            .map(|(index, &statement)| {
                let mut rendered = self.render_statement(statement, width, index + 1 == stmt_ptrs.len());
                if unsteppable_at.is_some_and(|at| index >= at)
                    && !self.options.suppress_sequencing_comments
                {
                    // This statement and everything nested inside it was never stepped, so every annotation
                    // `annotate` derived from a NYES in here is noise — each reports a state reached by NOT
                    // evaluating, not a finding. Strip them all (the whole block, not just its first line,
                    // because an unstepped nested brane renders its own untouched members too). The first
                    // unsteppable statement then gets the real reason; the rest are covered by the
                    // full-line comment above them (§6.5a).
                    for line in rendered.iter_mut() {
                        if let Some(at) = line.find("  !!") {
                            line.truncate(at);
                        }
                    }
                    if Some(index) == unsteppable_at
                        && let Some(reason) = self.storage.alarm_reason(fir)
                        && let Some(first) = rendered.first_mut()
                    {
                        append_before_comment(first, &format!("  !! NK: unsteppable — {reason}"));
                    }
                }
                rendered
            })
            .collect();

        // Foolish Standard Formatting: ONE STATEMENT PER LINE, always (§4.1.1). A non-empty brane never
        // collapses onto a single line, however short, and `width` is not consulted — only the multi-line
        // form exists. That is what makes the `!!` annotation scheme (§4) sound: an annotation reads to
        // end-of-line, so two statements sharing a line means the first one's comment swallows the second.
        let mut lines = vec![format!("{chars}{{")];
        // §6.5a's annotation normally rides on the FIRST UNSTEPPABLE statement — but when the cause is the
        // brane's LAST statement there is no statement after it to carry it, and the reader would see a
        // silently-NK brane. In that case the opener carries it instead, so the finding is never invisible.
        if unsteppable_at.is_none()
            && !self.options.suppress_sequencing_comments
            && self.storage.unsteppable_cause(fir).is_some()
            && let Some(reason) = self.storage.alarm_reason(fir)
            && let Some(opener) = lines.first_mut()
        {
            opener.push_str(&format!("  !! NK: unsteppable — {reason}"));
        }
        for (index, statement) in statements.into_iter().enumerate() {
            // FOOP-86 §6.5a: a correctly-indented full-line comment marks that the rest of the brane went
            // unstepped. It sits immediately ABOVE the statements it describes, per AGENTS.md's comment
            // style (a full-line comment marks the code BELOW it), and at the same indentation as those
            // statements so the rendering stays valid, re-parseable Foolish.
            if unsteppable_at.is_some_and(|at| index == at + 1)
                && !self.options.suppress_sequencing_comments
            {
                // A blank line before a full-line comment, none after, per AGENTS.md §"Comment style in
                // Foolish einmo inputs" rule 3: the space above separates it from what precedes, and its
                // tightness below is what marks the lines it describes.
                lines.push(String::new());
                lines.push(format!(
                    "{}!! the rest of this brane was not stepped",
                    " ".repeat(BODY_INDENT)
                ));
            }
            lines.extend(
                statement
                    .into_iter()
                    .map(|line| format!("{}{line}", " ".repeat(BODY_INDENT))),
            );
        }
        lines.push("}".to_string());
        lines
    }

    fn render_statement(&self, statement: FirPointer, width: usize, is_last: bool) -> Vec<String> {
        let cursor = FirCursor::new(statement, self.storage);
        // FOOP-37 §17: a statement written `@name = e` is printed that way.
        let shown_name = cursor
            .as_stmt_identifier()
            .filter(|identifier| identifier.searchable_name() != ANON_STMT_NAME)
            .map(|identifier| {
                let at = if identifier.is_read_by_reference() {
                    "@"
                } else {
                    ""
                };
                format!("{at}{}", identifier.searchable_name())
            });
        let name = shown_name.as_deref();
        let Some(&body) = cursor.foolish_children().first() else {
            return vec!["???".to_string()];
        };

        let body_cursor = FirCursor::new(body, self.storage);
        // FOOP-75 §4.1, "transparency when settled": the attached form applies ONLY to statements that
        // still SHOW their search structure — unsettled, or settled NK. A head/tail index that already
        // resolved renders as the value it found, exactly as `z = b$` renders `z=3`. Without this guard the
        // attached branch fires on the body's SHAPE (an anchored index at offset 0/-1) before
        // `render_process_or_result` can collapse a conclusive result, so `first = data#0` rendered `first
        // =^ data` while the adjacent `second = data#1` rendered `20` — two identical, both-resolved
        // statements rendering in different shapes, and the `10` lost entirely. Caught reviewing
        // `foop/41/offset_access_forward` against its old-suite baseline.
        let body_is_conclusive = body_cursor
            .ubc_children()
            .first()
            .is_some_and(|&result| self.storage.get_nyes(result).is_conclusive());
        let attached = match body_cursor.node() {
            FirSpec::Index {
                offset,
                anchored: true,
                contexted: false,
                ..
            } if matches!(offset, 0 | -1)
                && name.is_some()
                && !body_is_conclusive
                && body_cursor
                    .foolish_children()
                    .first()
                    .is_some_and(|&anchor| self.is_safe_attached_anchor(anchor)) =>
            {
                Some(*offset)
            }
            _ => None,
        };
        let mut lines = if let Some(offset) = attached {
            let anchor = body_cursor
                .foolish_children()
                .first()
                .map(|&child| self.render_written_operand_inline(child, width, Some(statement)))
                .unwrap_or_else(|| "???".to_string());
            let marker = if offset == 0 { "^" } else { "$" };
            let mut attached = vec![format!("{} ={marker} {anchor}", name.unwrap())];
            self.annotate(body, &mut attached);
            attached
        } else {
            let prefix = name.map_or(0, |name| name.chars().count() + 3);
            let mut rendered = self.render_expr(body, width.saturating_sub(prefix), Some(statement), true);
            if let Some(name) = name
                && let Some(first) = rendered.first_mut()
            {
                *first = format!("{name} = {first}");
            }
            rendered
        };

        if !is_last {
            append_before_comment(lines.last_mut().expect("statement has a line"), ";");
        }
        lines
    }

    /// Whether `anchor` is safe to write as the RHS of an attached-search
    /// statement (`name =$ anchor` / `name =^ anchor`, FOOP-75 §4).
    ///
    /// The attached spelling is defined as `name =SPEC RHS` meaning
    /// `name = RHS SPEC` (FOOP-75 §1/§2): the parser records the adjacent
    /// `=$`/`=^` run, parses the REST of the line as an ordinary RHS
    /// expression, then replays the recorded suffix against it. That replay
    /// requires the RHS to parse as a complete, self-contained primary
    /// expression on its own — which fails whenever the anchor RENDERS with
    /// a leading search-operator marker (`?`, `~`, `#`, `^`, bare `$`) and no
    /// grounding identifier/brane before it, since a bare marker is not a
    /// valid standalone primary outside this same attached path (verified
    /// live: `d =$ #-1` and `same =$ ?=1` both fail with FOOP-75 §6's
    /// "attached search specification is ambiguous", while `d = #-1$` and
    /// `same = (?=1)$` both parse).
    ///
    /// This is NOT simply "the anchor's own `anchored` flag": an unanchored
    /// NAME search with a canonical pattern (a bare identifier reference
    /// like `b`) renders as plain `b` — no marker at all — via
    /// [`render_search`]'s `canonical_name_pattern` branch, and is exactly
    /// FOOP-75's own canonical example (`tail_of_b =$ b;`). Only the cases
    /// that keep a marker in their rendering are unsafe: an unanchored value
    /// search (always `?=`/`~=`-prefixed), an unanchored search whose
    /// pattern is not a bare name (`?(...)`), or any unanchored index/seek
    /// (`#N`, `^`, `$`, all marker-only with no anchor to ground them).
    fn is_safe_attached_anchor(&self, anchor: FirPointer) -> bool {
        match FirCursor::new(anchor, self.storage).node() {
            FirSpec::Search { anchored: true, .. } => true,
            FirSpec::Search {
                anchored: false,
                is_value_search: false,
                pattern,
                ..
            } => canonical_name_pattern(pattern).is_some(),
            FirSpec::Search {
                anchored: false,
                is_value_search: true,
                ..
            } => false,
            FirSpec::Index { anchored, .. } => *anchored,
            _ => true,
        }
    }

    fn annotate(&self, fir: FirPointer, lines: &mut [String]) {
        if self.options.suppress_sequencing_comments {
            return;
        }
        // A brane's own NYES is a rollup of its members (decide_nyes_due_to_children);
        // each member already carries its own accurate annotation on its own line, so
        // repeating the derived state — or worse, a borrowed child's NK reason — on the
        // opening `{` is redundant noise, not information otherwise unrecoverable from
        // the output (§4's own test for whether an annotation earns its place). The
        // written brane, re-stepped, reaches the same member states (§2.1), so nothing
        // is lost by leaving the bracket bare.
        //
        // The one exception: a DIRECT alarm on the brane itself (`alarm_reason`, a
        // per-pointer field with no recursion into children — contrast `nk_reason`,
        // which deliberately walks into children and is exactly the borrowing this
        // rule avoids). The step-cap/iteration alarm is set only on the composed
        // root, which is a brane with no member of its own carrying that reason —
        // suppressing it unconditionally would silently discard the one piece of
        // information nowhere else in the output, defeating §2.1's debugging intent.
        // The rule keys on what this node RENDERS AS, not only on its own
        // kind. A node that renders as a brane includes §5.2's case — an NK
        // Index/Search whose result is a brane, which now renders that brane
        // rather than reverting — and its opening `{` must stay bare for the
        // same reason a plain brane's does: the members carry the accurate
        // per-line annotations, and a rollup on the brace is an echo (here it
        // was a bare `!! NK: unknown`, which says strictly less than the
        // member lines below it).
        // `lines.len() > 1` is the operative test for the second arm: the
        // justification is that MEMBER LINES already carry the accurate
        // annotations, which only holds when the brane actually expanded
        // across lines here. A search whose result is a brane but which
        // rendered to ONE line (`stuck = f1`) has no member lines of its own,
        // so it keeps its annotation like any other single-line node.
        let cursor = FirCursor::new(fir, self.storage);
        let renders_as_brane = matches!(cursor.node(), FirSpec::Brane { .. } | FirSpec::ConcatHelper)
            || (lines.len() > 1
                && cursor.ubc_children().first().is_some_and(|&result| {
                    matches!(
                        FirCursor::new(result.value(self.storage), self.storage).node(),
                        FirSpec::Brane { .. }
                    )
                }));
        let warnings = &self.options.warnings;
        let state = self.storage.get_nyes(fir);
        if renders_as_brane {
            // A DIRECT alarm on the brane (the step cap's `step budget exhausted`, set only on the composed
            // root) is the one finding no member line carries, so it is governed by its own switch rather
            // than by `warn_brane_nk`.
            if warnings.warn_iteration_excess && self.storage.alarm_reason(fir).is_some() {
                // Emitted on its OWN LINE, BEFORE the brane's opener, rather than trailing the `{`. This is
                // a whole-program finding — evaluation did not finish — not a remark about the brace it
                // would otherwise sit on, and §4.2 makes a full-line comment above the construct the way
                // such a comment marks what follows it. `render_expr`'s caller prepends it (see
                // `prepend_alarm_line`), because `annotate` may only touch existing lines.
            } else if state == Nyes::Nk && warnings.warn_brane_nk {
                let annotation = format!("NK: {}", self.nk_reason(fir));
                if let Some(first) = lines.first_mut() {
                    first.push_str("  !! ");
                    first.push_str(&annotation);
                }
            } else if state == Nyes::Braning && warnings.warn_braning {
                // BRANING is the one rollup state a brane advertises by default. Reaching the sequencer
                // still BRANING is abnormal — sequencing normally runs on settled FIR — so unlike an NK
                // rollup (which the member lines already explain, hence `warn_brane_nk` defaulting off)
                // this one is worth alarming the reader about, precisely BECAUSE it is not normal.
                if let Some(first) = lines.first_mut() {
                    first.push_str("  !! BRANING");
                }
            }
            return;
        }
        let annotation = match state {
            // Pre-constanic: evaluation did not finish. Shares `warn_braning`
            // because it is the same abnormality BRANING reports.
            Nyes::Prembrionic | Nyes::Embryonic | Nyes::Braning if warnings.warn_braning => {
                Some(state.to_string())
            }
            // ECONSTANIC and WOCONSTANIC are ORDINARY outcomes — an unanchored miss that may still
            // recoordinate (FOOP-23), and dependencies that settled without a value. Off by default:
            // annotating every one buries the findings that matter.
            Nyes::Econstanic if warnings.warn_econstanic => Some(state.to_string()),
            Nyes::Woconstanic if warnings.warn_woconstanic => Some(state.to_string()),
            Nyes::Nk if warnings.warn_nk => Some(format!("NK: {}", self.nk_reason(fir))),
            _ => None,
        };
        if let (Some(annotation), Some(first)) = (annotation, lines.first_mut()) {
            first.push_str("  !! ");
            first.push_str(&annotation);
        }
    }

    fn nk_reason(&self, fir: FirPointer) -> String {
        let cursor = FirCursor::new(fir, self.storage);
        let reason = if let Some(reason) = cursor.as_nk_reason() {
            if reason == "division by zero" {
                "DIV-BY-ZERO: division by zero".to_string()
            } else {
                reason.to_string()
            }
        } else if let Some(reason) = self.storage.alarm_reason(fir) {
            reason.to_string()
        } else if let Some(&result) = cursor.ubc_children().first() {
            self.nk_reason(result)
        } else {
            match cursor.node() {
                FirSpec::Search { anchored: true, .. } => "anchored search found no match".to_string(),
                FirSpec::Index { anchored: true, .. } => cursor
                    .foolish_children()
                    .first()
                    .and_then(|&anchor| FirCursor::new(anchor.value(self.storage), self.storage).as_i64())
                    .map_or_else(
                        || "anchored index found no match".to_string(),
                        |value| format!("{value} is not a brane"),
                    ),
                _ => cursor
                    .foolish_children()
                    .iter()
                    .copied()
                    .find(|&child| self.storage.get_nyes(child) == Nyes::Nk)
                    .map_or_else(|| "unknown".to_string(), |child| self.nk_reason(child)),
            }
        };
        sanitize_reason(&reason)
    }
}

fn canonical_name_pattern(pattern: &str) -> Option<&str> {
    let unwrapped = pattern
        .strip_prefix('^')
        .and_then(|inner| inner.strip_suffix('$'))
        .unwrap_or(pattern);
    (!unwrapped.is_empty()
        && unwrapped
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, 'ˍ' | '_' | '\'')))
    .then_some(unwrapped)
}

fn append_before_comment(line: &mut String, suffix: &str) {
    if let Some(index) = line.find("  !!") {
        line.insert_str(index, suffix);
    } else {
        line.push_str(suffix);
    }
}

/// Removes the space a line-join leaves just inside a brane's braces.
///
/// Since §4.1.1 made one-statement-per-line universal, a brane's `{` and `}`
/// always sit on their own lines, so collapsing one to a single line joins
/// them with spaces: `{ 1; 2; 'True }`. Foolish Standard Formatting writes
/// the tight form, `{1; 2; 'True}`. Applied only when collapsing TO one line
/// (the inline-operand helpers); the multi-line form never needs it.
fn tighten_braces(text: &str) -> String {
    text.replace("{ ", "{").replace(" }", "}")
}

/// The banner for the two whole-program stepping alarms ([`STEP_BUDGET_ALARM`], [`NESTING_ALARM`]), which
/// `prepend_alarm_line` phrases for a human reader. Any other alarm prints its own text verbatim.
fn banner_for(reason: &str) -> Option<&'static str> {
    if reason == crate::fvm_storage::STEP_BUDGET_ALARM {
        Some("!! This Foolish program did not complete stepping within the step budget !!")
    } else if reason == crate::fvm_storage::NESTING_ALARM {
        Some("!! This Foolish program did not complete stepping: it nests too deeply !!")
    } else {
        None
    }
}

fn sanitize_reason(reason: &str) -> String {
    let one_line = reason
        .replace(['\n', '\r', '①'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if one_line.chars().count() <= NK_REASON_LIMIT {
        return one_line;
    }
    let mut truncated = one_line
        .chars()
        .take(NK_REASON_LIMIT.saturating_sub(1))
        .collect::<String>();
    truncated.push('…');
    truncated
}

/// Whether rendered `text` ENDS in a name pattern: a `?` or `~` search operator followed only by name
/// characters. Such a pattern runs up to the next delimiter and would swallow a following mark closer.
fn ends_in_a_name_pattern(text: &str) -> bool {
    let name_char = |c: char| c.is_alphanumeric() || c == '_' || c == '\u{02CD}';
    let head = text.trim_end_matches(name_char);
    head.len() < text.len() && (head.ends_with('?') || head.ends_with('~'))
}

#[cfg(test)]
mod tests {
    use super::{SequenceMode, SequenceOptions, SequenceWarnings, Ubca2Sequencer, sanitize_reason};
    use crate::fvm_storage::{
        FVMStorage, FirCursor, FirPointer, FirSpec, compose_program_with_system, program_result,
        step_to_constanic,
    };
    use foolish_core::fir::Nyes;

    fn evaluated_body(source: &str, statement_index: usize) -> (FVMStorage, FirPointer) {
        let mut storage = FVMStorage::new();
        let roots = compose_program_with_system(&mut storage, source).expect("source compiles");
        let composed_root = roots[0];
        step_to_constanic(&mut storage, composed_root).expect("source settles");
        let program = program_result(&storage, composed_root).expect("program result exists");
        let statement = FirCursor::new(program, &storage)
            .stmt_at(statement_index)
            .expect("statement exists");
        let body = FirCursor::new(statement, &storage).foolish_children()[0];
        (storage, body)
    }

    fn evaluated_program(source: &str) -> (FVMStorage, FirPointer) {
        let mut storage = FVMStorage::new();
        let roots = compose_program_with_system(&mut storage, source).expect("source compiles");
        let composed_root = roots[0];
        step_to_constanic(&mut storage, composed_root).expect("source settles");
        let program = program_result(&storage, composed_root).expect("program result exists");
        (storage, program)
    }

    fn assert_foolish_body(source: &str, statement_index: usize, expected: &str) {
        let (storage, fir) = evaluated_body(source, statement_index);
        assert_eq!(
            Ubca2Sequencer::format(&storage, fir, SequenceMode::Foolish),
            expected
        );
    }

    fn evaluate_and_render_program(source: &str) -> String {
        let (storage, program) = evaluated_program(source);
        Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish)
    }

    // T4b-i…iv (FOOP-86 §3.2, §Test Plan): the arena-native `Detailed` renderer has no byte-compatibility
    // target — the old delegation tests it replaced (`detailed_delegates_for_*`) asserted equality with the
    // very bridge this FOOP deletes, so they are superseded here rather than kept.

    /// T4b-i — `Detailed` renders every FIR kind in the surviving corpus without panicking. The cheapest
    /// thorough check: walk every input, evaluate, render in `Detailed`, and require non-empty output.
    #[test]
    fn detailed_renders_every_fir_kind() {
        fn foo_inputs_under(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
            fn walk(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
                let Ok(entries) = std::fs::read_dir(dir) else {
                    return;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, root, out);
                    } else if path.extension().is_some_and(|ext| ext == "foo") {
                        out.push(path.strip_prefix(root).unwrap().to_path_buf());
                    }
                }
            }
            let mut paths = Vec::new();
            walk(dir, dir, &mut paths);
            paths
        }

        let suite_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("einmo_suite/input");
        let inputs = foo_inputs_under(&suite_dir);
        assert!(!inputs.is_empty(), "no einmo_suite inputs found to check");

        let mut failures = Vec::new();
        for rel in &inputs {
            let source = match std::fs::read_to_string(suite_dir.join(rel)) {
                Ok(s) => s,
                Err(err) => {
                    failures.push(format!("{}: could not read input: {err}", rel.display()));
                    continue;
                }
            };
            let mut storage = FVMStorage::new();
            let Ok(roots) = compose_program_with_system(&mut storage, &source) else {
                failures.push(format!("{}: compilation failed", rel.display()));
                continue;
            };
            for root in roots {
                let _ = step_to_constanic(&mut storage, root);
                let target = program_result(&storage, root).unwrap_or(root);
                let rendered = Ubca2Sequencer::format(&storage, target, SequenceMode::Detailed);
                if rendered.is_empty() {
                    failures.push(format!("{}: Detailed rendering was empty", rel.display()));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{} case(s) produced no Detailed output:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    /// T4b-ii — `Detailed` shows what the old bridge dropped: a resolved search's direction and contexting.
    /// This is the test that proves the rewrite was worth doing (§1.2, §3.2), not merely a port of the old
    /// view.
    #[test]
    fn detailed_shows_search_direction_and_contexting() {
        // `steps~bake` is an ANCHORED FORWARD name search; `&?prep` is a CONTEXTED backward search chained
        // off `bake`'s found position. Both fields must be visible in the dump.
        let (storage, program) =
            evaluated_program("{steps={prep=7;bake=40;cool=9;};back_step=steps~bake&?prep;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Detailed);
        assert!(
            rendered.contains("forward=true"),
            "forward search direction missing from Detailed output:\n{rendered}"
        );
        assert!(
            rendered.contains("contexted=true"),
            "contexted flag missing from Detailed output:\n{rendered}"
        );
    }

    /// T4b-iii — `Detailed` and `Foolish` are genuinely different renderings of the same FIR (guards
    /// against the mode silently collapsing to one implementation).
    #[test]
    fn detailed_differs_from_foolish() {
        let (storage, program) = evaluated_program("{x=3+4;}");
        let foolish = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        let detailed = Ubca2Sequencer::format(&storage, program, SequenceMode::Detailed);
        assert_ne!(foolish, detailed);
    }

    /// T4b-iv — `Detailed` is deterministic: rendering the same settled FIR
    /// twice produces identical output.
    #[test]
    fn detailed_is_deterministic() {
        let (storage, program) = evaluated_program("{b={x=3;};r=b?x;}");
        let first = Ubca2Sequencer::format(&storage, program, SequenceMode::Detailed);
        let second = Ubca2Sequencer::format(&storage, program, SequenceMode::Detailed);
        assert_eq!(first, second);
    }

    #[test]
    fn foolish_collapses_conclusive_processes_to_values() {
        assert_foolish_body("{x=3+4;}", 0, "7");
        assert_foolish_body("{b={x=3;};r=b?x;}", 1, "3");
    }

    #[test]
    fn foolish_retains_inconclusive_processes_as_source() {
        assert_foolish_body("{x=1/0;}", 0, "1 / 0  !! NK: DIV-BY-ZERO: division by zero");
        assert_foolish_body("{r=missing;}", 0, "missing");
        assert_foolish_body(
            "{b={x=3;};r=b?missing;}",
            1,
            "b?missing  !! NK: anchored search found no match",
        );
    }

    #[test]
    fn foolish_preserves_stay_wrappers() {
        assert_foolish_body("{x=1;sf=<x>;sff=<<x>>;}", 1, "<x>");
        assert_foolish_body("{x=1;sf=<x>;sff=<<x>>;}", 2, "<<x>>");
    }

    #[test]
    fn foolish_standardizes_attached_indexes() {
        // An UNSETTLED head/tail keeps the attached spelling — a settled one renders its value instead
        // (FOOP-75 §4.1; see `foolish_settled_head_tail_renders_its_value_not_the_attached_form`). `{}` has
        // no head, so this index cannot settle.
        let (storage, program) = evaluated_program("{b={};A=b$;}");
        assert_eq!(
            Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish),
            "{\n  b = {};\n  A =$ b  !! NK: anchored index found no match\n}"
        );
    }

    #[test]
    fn foolish_renders_branes_and_the_supported_nested_concatenation_case() {
        assert_foolish_body("{x={a=1;b=2;};}", 0, "{\n  a = 1;\n  b = 2\n}");
        let (storage, program) = evaluated_program("{f=3;a=2;b={f1=f;f2=a;f3=not_found;};}");
        assert_eq!(
            Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish),
            "{\n  f = 3;\n  a = 2;\n  b = {\n    f1 = 3;\n    f2 = 2;\n    f3 = notˍfound\n  }\n}",
            "a brane's own derived state is a rollup of its members and must not repeat as a \
             comment on its opening brace — each member already carries its own accurate \
             annotation, so the outer and inner brace lines here stay bare"
        );
    }

    #[test]
    fn foolish_renders_leaves_names_and_indexes_as_foolish_source() {
        assert_foolish_body("{x=-8;}", 0, "-8");
        assert_foolish_body("{x=???;}", 0, "???  !! NK: ??? literal");
        assert_foolish_body("{b={x=3;};r=b#0;}", 1, "3");

        let (storage, program) = evaluated_program("{my_var=2;λ=3;}");
        assert_eq!(
            Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish),
            "{\n  myˍvar = 2;\n  λ = 3\n}"
        );
    }

    /// §3's Creation and Characterized-brane rows: a bare creation renders `⬤`; a NAMED creation
    /// (FOOP-33's null-characterized statement) renders its original name; a characterized brane
    /// keeps its `a'b'` prefix.
    #[test]
    fn foolish_renders_creations_and_characterized_branes() {
        // A bare creation renders `⬤`, whether anonymous or the RHS of the
        // null-characterized statement that names it (FOOP-33) — naming
        // does not change what the DEFINING statement's own RHS renders as.
        assert_foolish_body("{x=⬤;}", 0, "⬤");
        assert_foolish_body("{'k=⬤;}", 0, "⬤");

        // A statement that REFERENCES an already-named creation elsewhere
        // renders that creation's original name, not `⬤`.
        let (storage, program) = evaluated_program("{'k=⬤;j='k;}");
        assert_eq!(
            Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish),
            "{\n  'k = ⬤;\n  j = 'k\n}"
        );

        let (storage, program) = evaluated_program("{characterized=a'b'{v=1};}");
        assert_eq!(
            Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish),
            "{\n  characterized = a'b'{\n    v = 1\n  }\n}"
        );
    }

    #[test]
    fn foolish_flags_change_only_annotations_and_layout() {
        let (storage, program) = evaluated_program("{x=1/0;}");
        let annotated = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        let without_nk = Ubca2Sequencer::format_with(
            &storage,
            program,
            &SequenceOptions {
                warnings: SequenceWarnings {
                    warn_nk: false,
                    ..SequenceWarnings::default()
                },
                ..SequenceOptions::default()
            },
        );
        assert_eq!(
            annotated, "{\n  x = 1 / 0  !! NK: DIV-BY-ZERO: division by zero\n}",
            "the enclosing brane's own derived NK state must not repeat the member's reason \
             on the opening brace"
        );
        assert_eq!(without_nk, "{\n  x = 1 / 0\n}");

        let (storage, program) = evaluated_program("{a=1;b=2;c=3;}");
        let narrow = Ubca2Sequencer::format_with(
            &storage,
            program,
            &SequenceOptions {
                width: 8,
                ..SequenceOptions::default()
            },
        );
        assert!(narrow.contains("\n  a = 1;"), "narrow rendering was {narrow}");
    }

    #[test]
    fn foolish_suppress_sequencing_comments_overrides_comment_nk_and_state_annotations() {
        let (storage, program) = evaluated_program("{x=1/0;}");
        let suppressed_nk = Ubca2Sequencer::format_with(
            &storage,
            program,
            &SequenceOptions {
                suppress_sequencing_comments: true,
                ..SequenceOptions::default()
            },
        );
        assert_eq!(
            suppressed_nk, "{\n  x = 1 / 0\n}",
            "the override must silence NK's annotation just as warn_nk: false does"
        );
        let suppressed_nk_even_when_comment_nk_true = Ubca2Sequencer::format_with(
            &storage,
            program,
            &SequenceOptions {
                warnings: SequenceWarnings::verbose(),
                suppress_sequencing_comments: true,
                ..SequenceOptions::default()
            },
        );
        assert_eq!(
            suppressed_nk_even_when_comment_nk_true, "{\n  x = 1 / 0\n}",
            "suppress_sequencing_comments must win even when EVERY warning is switched on — \
             it is an override, not a peer flag"
        );

        // A WOCONSTANIC state comment (verbose only, since it is off by default) must also
        // be silenced by the override, proving it is not NK-specific.
        let (storage, program) = evaluated_program("{b={x=3;};r=b?missing;}");
        let annotated = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            annotated.contains("!!"),
            "sanity: this program normally carries a state comment; got:\n{annotated}"
        );
        let suppressed_state = Ubca2Sequencer::format_with(
            &storage,
            program,
            &SequenceOptions {
                suppress_sequencing_comments: true,
                ..SequenceOptions::default()
            },
        );
        assert!(
            !suppressed_state.contains("!!"),
            "suppress_sequencing_comments must silence state annotations too, not just NK; \
             got:\n{suppressed_state}"
        );
    }

    #[test]
    fn foolish_width_preserves_atoms_and_indents_nested_branes() {
        let source = "{outer={an_unsplittable_identifier_that_exceeds_the_budget=1;alpha=2;beta=3;};}";
        let (storage, program) = evaluated_program(source);
        let rendered = Ubca2Sequencer::format_with(
            &storage,
            program,
            &SequenceOptions {
                width: 24,
                ..SequenceOptions::default()
            },
        );
        assert!(
            rendered.contains("outer = {\n"),
            "nested brane did not break: {rendered}"
        );
        assert!(
            rendered.contains("    anˍunsplittableˍidentifierˍthatˍexceedsˍtheˍbudget = 1;"),
            "long atom was altered: {rendered}"
        );
        assert!(
            rendered.contains("\n    alpha = 2;"),
            "nested body was not indented: {rendered}"
        );
    }

    /// T7's remaining two width exceptions (§4.1): an annotation pushing a line over budget must not be
    /// split or otherwise mangled — it is appended AFTER the width-aware line-breaking decision, never
    /// influencing it (`render_statement` calls `annotate` on the already- rendered lines) — and a
    /// genuinely over-width echoed source statement must render exactly as written, since Foolish has no
    /// line-continuation syntax to break it with.
    #[test]
    fn foolish_width_exceptions_render_intact_not_mangled() {
        // A narrow width so a short expression's own annotation alone pushes
        // the line over budget, while the expression itself would easily fit.
        let (storage, program) = evaluated_program("{x=1/0;}");
        let annotated = Ubca2Sequencer::format_with(
            &storage,
            program,
            &SequenceOptions {
                width: 8,
                ..SequenceOptions::default()
            },
        );
        assert!(
            annotated.contains("x = 1 / 0  !! NK: DIV-BY-ZERO: division by zero"),
            "an annotation pushing a line over a narrow budget must render intact, not be \
             split across lines or truncated by the WIDTH logic (only the reason's own 60-char \
             cap applies, and this reason is under that): {annotated}"
        );

        // An identifier long enough to exceed even the default 108-column budget on its own, echoed as
        // written source (an operand, not a statement name) rather than broken.
        let long_ident = "an_identifier_that_is_deliberately_constructed_to_exceed_even_the_default_one_hundred_and_eight_column_budget_all_by_itself";
        assert!(long_ident.len() > 108);
        let source = format!("{{sum={long_ident}+1;}}");
        let (storage, program) = evaluated_program(&source);
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        let expected_operand = long_ident.replace('_', "ˍ");
        assert!(
            rendered.contains(&expected_operand),
            "an over-width echoed operand must render whole, not truncated or split \
             (Foolish has no line-continuation syntax): {rendered}"
        );
    }

    #[test]
    fn foolish_annotations_are_separator_safe() {
        assert_eq!(sanitize_reason("first①\nsecond\rthird"), "first second third");
        let contract = include_str!("../einmo_suite/input/foop/36/rendering_contract.foo");
        assert!(!contract.contains('①'));
        assert!(contract.contains("\n  !!!\n"));
        assert!(contract.contains("!!!\n\n  leaves"));
    }

    #[test]
    fn foolish_rendering_round_trips_constanic_programs() {
        for source in [
            "{x=3+4;}",
            "{r=missing;}",
            "{x=1/0;}",
            "{b={x=3;};r=b?missing;}",
            "{b={a=1;b=5;};r=b?=5;}",
            "{b={x=3;};r=b#0;}",
            "{x=1;sf=<x>;sff=<<x>>;}",
            "{x={a=1}{b=2};}",
            "{x=???;}",
            "{f=3;a=2;b={f1=f;f2=a;f3=not_found;};}",
        ] {
            let first = evaluate_and_render_program(source);
            let second = evaluate_and_render_program(&first);
            assert_eq!(second, first, "rendering drifted for {source}: {first}");
        }
    }

    #[test]
    fn foolish_preconstanic_rendering_parses_without_state_syntax() {
        let mut seen = Vec::new();

        for program in ["{a=missing;b=a+absent;}", "{x=1+2;}", "{x={a=1;b=2;};}"] {
            let mut storage = FVMStorage::new();
            let roots = compose_program_with_system(&mut storage, program).expect("source compiles");
            let root = roots[0];

            for _ in 0..32 {
                let root_rendered = Ubca2Sequencer::format(&storage, root, SequenceMode::Foolish);
                compose_program_with_system(&mut FVMStorage::new(), &root_rendered)
                    .expect("pre-constanic rendering parses");

                let root_cursor = FirCursor::new(root, &storage);
                let mut candidates = vec![root];
                for statement_index in 0..root_cursor.stmt_count().unwrap_or(0) {
                    if let Some(statement) = root_cursor.stmt_at(statement_index) {
                        candidates.push(statement);
                        candidates.extend(FirCursor::new(statement, &storage).foolish_children());
                    }
                }
                for candidate in candidates {
                    let state = storage.get_nyes(candidate);
                    if !matches!(state, Nyes::Prembrionic | Nyes::Embryonic | Nyes::Braning)
                        || seen.contains(&state)
                    {
                        continue;
                    }
                    let rendered = Ubca2Sequencer::format(&storage, candidate, SequenceMode::Foolish);
                    for line in rendered.lines() {
                        let source = line.split("  !!").next().unwrap_or(line);
                        assert!(
                            !["PREMBRYONIC", "EMBRYONIC", "BRANING", "ECONSTANIC", "WOCONSTANIC"]
                                .iter()
                                .any(|token| source.contains(token)),
                            "state leaked into source syntax: {line}"
                        );
                    }
                    seen.push(state);
                }
                if storage.get_nyes(root).is_constanic() {
                    break;
                }
                root.step(&mut storage);
            }
        }

        let mut storage = FVMStorage::new();
        let search = storage.make_root(FirSpec::Search {
            pattern: "^missing$".to_string(),
            anchored: false,
            forward: false,
            is_value_search: false,
            contexted: false,
            by_ref: false,
        });
        search.step(&mut storage);
        assert_eq!(storage.get_nyes(search), Nyes::Embryonic);
        let rendered = Ubca2Sequencer::format(&storage, search, SequenceMode::Foolish);
        let wrapped = format!("{{x={rendered}\n;}}");
        compose_program_with_system(&mut FVMStorage::new(), &wrapped)
            .expect("embryonic search rendering parses");
        assert!(rendered.contains("  !! EMBRYONIC"));
        seen.push(Nyes::Embryonic);
        seen.sort_by_key(|state| match state {
            Nyes::Prembrionic => 0,
            Nyes::Embryonic => 1,
            Nyes::Braning => 2,
            _ => unreachable!("only pre-constanic states are recorded"),
        });

        assert_eq!(seen, vec![Nyes::Prembrionic, Nyes::Embryonic, Nyes::Braning]);
    }

    /// T2b's fourth case: a program halted MID-STEP, short of the iteration cap that settles it NK (that
    /// settled case is covered separately by `foolish_iteration_alarm_is_a_parseable_nk_annotation`). A
    /// bounded, small number of steps on the same self-referential program leaves the root pre-constanic —
    /// the renderer must still produce parseable output with no state token as syntax, and must NOT assert
    /// idempotence (§2.1 does not require it of pre-constanic FIR).
    #[test]
    fn foolish_mid_step_snapshot_renders_without_settling() {
        let mut storage = FVMStorage::new();
        let roots = compose_program_with_system(&mut storage, "{\n  f1 = { f1 }\n  stuck = f1;\n}")
            .expect("source compiles");
        let root = roots[0];

        for _ in 0..5 {
            root.step(&mut storage);
        }
        assert!(
            !storage.get_nyes(root).is_constanic(),
            "a handful of steps on a self-referential program must not have reached the \
             iteration cap yet — this is a genuine mid-step snapshot, not the settled case"
        );

        let rendered = Ubca2Sequencer::format(&storage, root, SequenceMode::Foolish);
        for token in ["PREMBRYONIC", "EMBRYONIC", "BRANING", "ECONSTANIC", "WOCONSTANIC"] {
            assert!(
                !rendered
                    .lines()
                    .any(|line| line.split("  !!").next().unwrap_or(line).contains(token)),
                "state leaked into source syntax via {token}: {rendered}"
            );
        }
        compose_program_with_system(&mut FVMStorage::new(), &rendered)
            .expect("mid-step rendering remains parseable Foolish source (Property 1)");
    }

    #[test]
    fn foolish_iteration_alarm_is_a_parseable_nk_annotation() {
        let (storage, roots) = crate::UbcaEvaluator
            .evaluate_arena("{\n  f1 = { f1 }\n  stuck = f1;\n}")
            .expect("evaluation returns an alarm-bearing FIR");
        let rendered = Ubca2Sequencer::format(&storage, roots[0], SequenceMode::Foolish);
        assert_eq!(
            rendered,
            "!! This Foolish program did not complete stepping within the step budget !!\n{\n  f1 = {\n    f1\n  };\n  stuck = f1  !! BRANING\n}",
            "the alarm is set DIRECTLY on the composed root (system_foo.rs's \
             non_settling_program_renders_nk_with_iteration_alarm regression guard) — the one \
             case where a brane's own annotation is not a redundant rollup of its members, \
             since no member line carries this reason. `stuck`'s own search never got a \
             chance to settle before the cap fired (still pre-constanic, BRANING), so its \
             line stays `stuck = f1` with no borrowed reason of its own; got:\n{rendered}"
        );
        compose_program_with_system(&mut FVMStorage::new(), &rendered)
            .expect("alarm rendering remains Foolish source");
    }

    /// Corpus bug (`foop/33/boolean/comparison_non_integer.foo`): an attached (`=$`/`=^`) anchor, or any
    /// inline operand, that renders MULTI-LINE (a brane too wide to inline, each member on its own
    /// `!!`-annotated line) must not be collapsed with a naive `.join(" ")` — the first line's trailing
    /// `!!` comment reads to end-of-line and swallows every line joined after it, including the anchor's
    /// own closing `}` and the statement's `;`. `render_inline`/`render_written_operand_inline` strip each
    /// line's own annotation before joining instead.
    #[test]
    fn foolish_multiline_inline_operands_drop_line_comments_before_joining() {
        let source = "{brane_operand = {1, {x = 5;}, 'lt}$;}";
        let (storage, program) = evaluated_program(source);
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            !rendered.contains("}  !! NK:") || rendered.trim_end().ends_with('}'),
            "an inner statement's `!!` comment must not appear ahead of the anchor's own \
             closing brace: {rendered}"
        );
        compose_program_with_system(&mut FVMStorage::new(), &rendered).unwrap_or_else(|e| {
            panic!("multi-line attached anchor must remain parseable: {e:?}\n{rendered}")
        });
    }

    /// Corpus bugs (`foop/33/comprehensive.foo`, `misc/unanchored_seek_with_head_tail.foo`): the attached
    /// spelling (`name =$ anchor`) is only safe when the anchor renders WITHOUT a leading bare
    /// search-operator marker. An unanchored value search (`?=1`) or an unanchored seek (`#-1`) both render
    /// with a leading marker and no grounding identifier — `is_safe_attached_anchor` must refuse the
    /// attached spelling for those and fall back to the ordinary postfix form, which parses unambiguously
    /// either way.
    #[test]
    fn foolish_attached_form_falls_back_to_postfix_for_unanchored_anchors() {
        for source in ["{a=1;same = ?=a&#-1;}", "{a=1;same = ?=1;}"] {
            let (storage, program) = evaluated_program(source);
            let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
            compose_program_with_system(&mut FVMStorage::new(), &rendered).unwrap_or_else(|e| {
                panic!(
                    "unanchored-anchor statement must not use an ambiguous attached form: {e:?}\n{rendered}"
                )
            });
        }

        let (storage, program) =
            evaluated_program("{a = 1; b = {10; 20; 30}; c = {10; 20; 30}; d = #-1$;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            !rendered.contains("=$ #-1") && !rendered.contains("=$ #"),
            "an unanchored seek anchor must not be written in the attached spelling, which is \
             ambiguous per FOOP-75 §6: {rendered}"
        );
        compose_program_with_system(&mut FVMStorage::new(), &rendered).unwrap_or_else(|e| {
            panic!("unanchored seek anchor must render as parseable postfix form: {e:?}\n{rendered}")
        });
    }

    /// FOOP-75's own canonical case must still use the attached spelling: a bare identifier reference (an
    /// unanchored NAME search with a canonical pattern) is safe and is exactly what
    /// `foolish_standardizes_attached_indexes` pins. This test guards the OTHER direction of the same fix —
    /// that tightening the safety check didn't overreach into refusing the safe case.
    #[test]
    fn foolish_attached_form_still_used_for_simple_identifier_anchor() {
        // Unsettled (an empty brane has no tail), so the search structure is still shown and the attached
        // spelling applies — with a plain identifier anchor, which `is_safe_attached_anchor` must keep
        // accepting.
        let (storage, program) = evaluated_program("{b={};A=b$;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("A =$ b"),
            "a plain identifier anchor must keep the attached spelling: {rendered}"
        );
    }

    /// The rendering of the one statement `r = …` of the UNEVALUATED program `{ statement }`.
    fn unevaluated_statement_rendering(statement: &str) -> String {
        let source = format!("{{\n  {statement}\n}}");
        let mut storage = FVMStorage::new();
        let roots = compose_program_with_system(&mut storage, &source).expect("source compiles");
        // The composed root also holds the system brane's statements; the program's one statement is the
        // line that carries its name.
        let all = Ubca2Sequencer::format(&storage, roots[0], SequenceMode::Foolish);
        all.lines()
            .map(|line| line.split("  !!").next().unwrap_or(line).trim())
            .find(|line| line.starts_with("r ="))
            .expect("the statement is rendered")
            .to_string()
    }

    /// Renders the UNEVALUATED program `{ statement }` and requires the rendering to be exactly `expected`
    /// and to parse to the tree the source parsed to (FOOP-36 §2 Property 3, at the one point where it is
    /// a plain tree comparison: nothing has collapsed to a value yet). `Astn` carries no source locations,
    /// so equality is equality of the program.
    fn assert_unevaluated_statement_renders_as(statement: &str, expected: &str) {
        let source = format!("{{\n  {statement}\n}}");
        let written = unevaluated_statement_rendering(statement);
        assert_eq!(written, expected, "rendering of `{statement}`");
        assert_eq!(
            foolish_parser::parse(&format!("{{\n  {written}\n}}")).expect("rendering parses"),
            foolish_parser::parse(&source).expect("source parses"),
            "`{statement}` rendered as `{expected}`, which is a different program"
        );
    }

    /// FOOP-26 §3 / FOOP-37 Part V: an unevaluated UFM renders as written, with a space wherever its own
    /// run of `<` would otherwise fuse with a mark inside it, and parses back to the source's own tree.
    #[test]
    fn foolish_unstay_mark_parses_to_the_source_tree() {
        for (statement, expected) in [
            ("r = <<<f>>>", "r = <<<f>>>"),
            ("r = <<<f>>> + 1", "r = <<<f>>> + 1"),
            ("r = {3} <<<f>>>", "r = {3} <<<f>>>"),
            ("r = ({3} <<<f>>>)$", "r =$ {3} <<<f>>>"),
            ("r = <<<{n = 3} f>>>", "r = <<<{n = 3} f>>>"),
            ("r = (<<<{n = 3} f>>>)$", "r =$ <<<{n = 3} f>>>"),
            ("r = <<< <<q>> >>>", "r = <<< <<q>> >>>"),
            ("r = <<< <q> >>>", "r = <<< <q> >>>"),
            ("r = << <<<q>>> + 1>>", "r = << <<<q>>> + 1>>"),
            ("r = < <<<q>>> >", "r = < <<<q>>> >"),
            ("r = <<<@q>>>", "r = <<<@q>>>"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }
    }

    /// A UFM that reached a value renders as that value; one that has not concluded renders as written.
    #[test]
    fn foolish_unstay_mark_renders_its_value_once_it_has_one() {
        let (storage, program) = evaluated_program(
            "{boom = 9; inner = {v = <<boom>>}; copy = <<<inner>>>; f = {p = <<#-1>>; r = <<p + 1>>}; g = <<<f>>>;}",
        );
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("v = 9"),
            "the concluded copy renders its value: {rendered}"
        );
        assert!(
            rendered.contains("g = <<<f>>>"),
            "the unconcluded one renders as written: {rendered}"
        );
    }

    /// FOOP-37 Part IV: `@` written directly on a search renders where it was written and parses back to
    /// the source's own tree.
    #[test]
    fn foolish_search_to_reference_parses_to_the_source_tree() {
        for (statement, expected) in [
            ("r = @p", "r = @p"),
            ("r = @p1 + @p2", "r = @p1 + @p2"),
            ("r = @p1 + p2", "r = @p1 + p2"),
            ("r = @#-2", "r = @#-2"),
            ("r = <<@q>>", "r = <<@q>>"),
            ("r = <@q>", "r = <@q>"),
            ("r = -@p", "r = -@p"),
            ("r = {3; 4} @add", "r = {3; 4} @add"),
            ("r = @t?k", "r = @t?k"),
            ("r = @t~key=({n; 0; 'eq}$)&#1", "r = @t~key=({n; 0; 'eq}$)&#1"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }
    }

    /// A mark whose content ENDS in a name-pattern search (`h?b`) must parenthesize that content: the
    /// parser reads the pattern up to the next delimiter and takes the mark's own `>` into it, so
    /// `<h?b>` does not parse (on `jia` too: `x = <h.b>` rendered `<h?b>`; the sources here are written with the
    /// parentheses because `h.b` parses to a different tree than the `h?b` it renders as). Found by FOOP-37 case
    /// `v03_every_read_of_a_waiting_reference_waits` through the corpus-wide round trip.
    #[test]
    fn foolish_mark_around_a_name_search_parenthesizes_it() {
        for (statement, expected) in [
            ("r = <(h?b)>", "r = <(h?b)>"),
            ("r = <<(h?b)>>", "r = <<(h?b)>>"),
            ("r = <<<(h?b)>>>", "r = <<<(h?b)>>>"),
            ("r = <(a + h?b)>", "r = <(a + h?b)>"),
            ("r = <(@h?b)>", "r = <(@h?b)>"),
            ("r = <(h~b)>", "r = <(h~b)>"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }
    }

    /// The same marks around content that does NOT end in a name pattern gain no parentheses, so no
    /// existing rendering moves.
    #[test]
    fn foolish_mark_around_other_content_gains_no_parentheses() {
        for (statement, expected) in [
            ("r = <h#1>", "r = <h#1>"),
            ("r = <<h$>>", "r = <<h$>>"),
            ("r = <t~key=({n; 0; 'eq}$)&#1>", "r = <t~key=({n; 0; 'eq}$)&#1>"),
            ("r = <a + b>", "r = <a + b>"),
            ("r = <<n>>", "r = <<n>>"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }
    }

    /// FOOP-37 §18: there is no `@` node in the FIR — the compiler distributes `@` onto the unanchored
    /// searches beneath it, and that is what is rendered. So `@` written around a parenthesis, a mark or
    /// a whole right-hand side renders in its distributed form: the same program, a different tree. The
    /// rendering is a fixed point (rendering it again changes nothing), and it compiles to the same
    /// flags.
    #[test]
    fn foolish_search_to_reference_around_a_group_renders_distributed() {
        for (statement, expected) in [
            ("r = @(p1 + p2)", "r = @p1 + @p2"),
            ("r =@ p1 + p2", "r = @p1 + @p2"),
            ("r = @<<q>>", "r = <<@q>>"),
            ("r = @<q + 1>", "r = <@q + 1>"),
            ("r = @({3; 4} add)", "r = {3; 4} @add"),
        ] {
            let written = unevaluated_statement_rendering(statement);
            assert_eq!(written, expected, "rendering of `{statement}`");
            assert_eq!(
                unevaluated_statement_rendering(&written),
                written,
                "the distributed form of `{statement}` renders as itself"
            );
        }
    }

    /// FOOP-37 §17: a statement written `@name = e` renders that way and parses back to the same tree.
    #[test]
    fn foolish_statement_read_by_reference_renders_its_at() {
        let source = "{\n  @p = q;\n  s = p\n}";
        let mut storage = FVMStorage::new();
        let roots = compose_program_with_system(&mut storage, source).expect("source compiles");
        let all = Ubca2Sequencer::format(&storage, roots[0], SequenceMode::Foolish);
        let written: Vec<&str> = all
            .lines()
            .map(|line| line.split("  !!").next().unwrap_or(line).trim())
            .filter(|line| line.starts_with("@p =") || line.starts_with("s ="))
            .collect();
        assert_eq!(written, ["@p = q;", "s = p"]);
        assert_eq!(
            foolish_parser::parse(&format!("{{\n  {}\n  {}\n}}", written[0], written[1])).unwrap(),
            foolish_parser::parse(source).unwrap()
        );
    }

    /// Corpus bug (`foop/37/u16_fibonacci.foo`, `r = <<tbl~key=({n, 2, 'lt}$)&#1>>`): the value pattern of
    /// a value search is parsed as arithmetic over PRIMARIES (`parse_arith_expr`), so a search suffix
    /// written after it belongs to the whole value search. `t~key={n; 2; 'lt}$&#1` is therefore
    /// `((t~key={…})$)&#1`, not the source's search for the tail of `{…}`. A pattern that is not such
    /// arithmetic keeps its parentheses; each expected text is checked against the source's tree.
    #[test]
    fn foolish_value_search_pattern_keeps_the_parentheses_it_needs() {
        for (statement, expected) in [
            ("r = t~key=({n; 2; 'lt}$)&#1", "r = t~key=({n; 2; 'lt}$)&#1"),
            // Arithmetic after a pattern is PART of the pattern, so the whole of it is grouped.
            ("r = t~key=({n; 2; 'lt}$) + 1", "r = t~key=({n; 2; 'lt}$ + 1)"),
            ("r = t~=(a b)&#1", "r = t~=(a b)&#1"),
            ("r = t~=(a`b)&#1", "r = t~=(a`b)&#1"),
            ("r = t~=(a?x)&#1", "r = t~=(a?x)&#1"),
            ("r = t?=(a#2)", "r = t?=(a#2)"),
            ("r = t~=(a$ + 1)&#1", "r = t~=(a$ + 1)&#1"),
            ("r = ?=({1}$)", "r = ?=({1}$)"),
            ("r = ?k=(a b)", "r = ?k=(a b)"),
            // The attached spelling replays its suffix against the whole right-hand side, but the
            // pattern inside that right-hand side still needs its own grouping.
            ("r = t~=(a$)$", "r =$ t~=(a$)"),
            ("r = t~=({1; 2} a)$", "r =$ t~=({1; 2} a)"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }

        // The corpus shape itself, evaluated: `<<…>>` keeps it written, and it must settle to itself.
        let rendered = render_and_require_stable("{t = {key = 1}; r = <<t~key=({n, 2, 'lt}$)&#1>>;}");
        assert!(rendered.contains("r = <<t~key=({n; 2; 'lt}$)&#1>>"), "{rendered}");
    }

    /// The other direction: a pattern the parser already reads whole — a literal, a name, a brane, a stay
    /// wrapper, an unanchored seek or value search, or arithmetic over those — gains no parentheses, even
    /// where the source wrote some. Signed baselines carry these spellings (`tbl~key='False&#1`).
    #[test]
    fn foolish_value_search_pattern_gains_no_parentheses_it_does_not_need() {
        for (statement, expected) in [
            ("r = t~key='False&#1", "r = t~key='False&#1"),
            ("r = t~key=x&#1", "r = t~key=x&#1"),
            ("r = t~=3&#1", "r = t~=3&#1"),
            ("r = t~=-3", "r = t~=-3"),
            ("r = t~=(-p)&#1", "r = t~=-p&#1"),
            ("r = t~=(p + q)&#1", "r = t~=p + q&#1"),
            ("r = t~=(p + q) + 1", "r = t~=p + q + 1"),
            ("r = t~={1; 2}&#1", "r = t~={1; 2}&#1"),
            ("r = t~=<x>&#1", "r = t~=<x>&#1"),
            ("r = t~=(#-2)&#1", "r = t~=#-2&#1"),
            ("r = t~=(?k=3)&#1", "r = t~=?k=3&#1"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }
    }

    /// An operator's operand keeps its parentheses exactly when the text without them parses to another
    /// tree. `+ -` bind looser than `* /`, both associate to the left, and a prefix operator takes one
    /// postfix expression — so `zz * yy + 1` is `(zz * yy) + 1`, `zz - yy - 1` is `(zz - yy) - 1`, and
    /// `--5` is not an expression at all (`misc/chained_unary_operators`). Concatenation binds looser than
    /// every operator. Each expected text is checked against the source's tree.
    #[test]
    fn foolish_operator_operand_keeps_the_parentheses_it_needs() {
        for (statement, expected) in [
            ("r = zz * (yy + 1)", "r = zz * (yy + 1)"),
            ("r = (zz + 1) * yy", "r = (zz + 1) * yy"),
            ("r = (zz - 1) / yy", "r = (zz - 1) / yy"),
            ("r = zz - (yy - 1)", "r = zz - (yy - 1)"),
            ("r = zz - (yy + 1)", "r = zz - (yy + 1)"),
            ("r = zz + (yy + 1)", "r = zz + (yy + 1)"),
            ("r = zz / (yy / 2)", "r = zz / (yy / 2)"),
            ("r = zz / (yy * 2)", "r = zz / (yy * 2)"),
            ("r = zz * (yy * 2)", "r = zz * (yy * 2)"),
            ("r = ((2 + 3) * (4 - 1)) / 5", "r = (2 + 3) * (4 - 1) / 5"),
            ("r = -(-5)", "r = -(-5)"),
            ("r = -(-(-3))", "r = -(-(-3))"),
            ("r = -(zz + 1)", "r = -(zz + 1)"),
            ("r = -(zz * 2)", "r = -(zz * 2)"),
            ("r = zz - (-(yy + 1))", "r = zz - -(yy + 1)"),
            ("r = (a b) + 1", "r = (a b) + 1"),
            ("r = 1 + (a b)", "r = 1 + (a b)"),
            ("r = (a`b) * 2", "r = (a`b) * 2"),
            ("r = -(a b)", "r = -(a b)"),
            ("r = t~=(p * (q + 1))", "r = t~=p * (q + 1)"),
            ("r = t~=((p + q) * 2)&#1", "r = t~=(p + q) * 2&#1"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }

        // Evaluated: what collapses is judged as the value it became, and what stays written keeps its
        // grouping and settles to itself.
        let rendered = render_and_require_stable(
            "{held = <<zz * (yy + 1)>>; missing = zz * (yy + 1); folded = zz * (2 + 1); \
              negative = zz - (1 - 4); done = 2 * (3 + 4);}",
        );
        for expected in [
            "held = <<zz * (yy + 1)>>;",
            "missing = zz * (yy + 1);",
            "folded = zz * 3;",
            "negative = zz - -3;",
            "done = 14",
        ] {
            assert!(
                rendered.contains(expected),
                "expected `{expected}` in:\n{rendered}"
            );
        }
    }

    /// The other direction: where the parser's own precedence and left-associativity already give the
    /// source's tree, no parentheses are written, whether or not the source wrote them.
    #[test]
    fn foolish_operator_operand_gains_no_parentheses_it_does_not_need() {
        for (statement, expected) in [
            ("r = a + b + c", "r = a + b + c"),
            ("r = (a + b) + c", "r = a + b + c"),
            ("r = (a - b) - c", "r = a - b - c"),
            ("r = (a + b) - c", "r = a + b - c"),
            ("r = (a * b) + c", "r = a * b + c"),
            ("r = a + (b * c)", "r = a + b * c"),
            ("r = a - (b / c)", "r = a - b / c"),
            ("r = (a / b) * c", "r = a / b * c"),
            ("r = (a * b) / c", "r = a * b / c"),
            ("r = (-a) * b", "r = -a * b"),
            ("r = a * (-b)", "r = a * -b"),
            ("r = (-a) + b", "r = -a + b"),
            ("r = a - (-b)", "r = a - -b"),
            ("r = a#2 + {1; 2}#3 * <x>", "r = a#2 + {1; 2}#3 * <x>"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }
    }

    /// The anchors parenthesized for `foop/37/u16_fibonacci` (see
    /// `foolish_concatenation_anchoring_a_search_keeps_its_parentheses`), held to the stronger standard:
    /// the rendering is not merely stable, it parses to the source's own tree.
    #[test]
    fn foolish_parenthesized_search_anchor_parses_to_the_source_tree() {
        for (statement, expected) in [
            ("r = ({3; 4} a)#2 + 1", "r = ({3; 4} a)#2 + 1"),
            (
                "r = ({n = n - 1} fib)$ + ({n = n - 2} fib)$",
                "r = ({n = n - 1} fib)$ + ({n = n - 2} fib)$",
            ),
            ("r = ((a b)#2 c)#3", "r = ((a b)#2 c)#3"),
            ("r = (f`g`a)^ + 1", "r = (f`g`a)^ + 1"),
            ("r = (a b)~x", "r = (a b)~x"),
            ("r = (a b)?x", "r = (a b)?x"),
            ("r = (a b)~x=1", "r = (a b)~x=1"),
            ("r = (a b)$&#1", "r = (a b)$&#1"),
            ("r = (p + q)#2 + 1", "r = (p + q)#2 + 1"),
            ("r = (-p)#2", "r = (-p)#2"),
            ("r = (a b)$", "r =$ a b"),
            ("r = (p + q)$", "r =$ p + q"),
            ("r = {1; 2}#2 + a#3", "r = {1; 2}#2 + a#3"),
        ] {
            assert_unevaluated_statement_renders_as(statement, expected);
        }
    }

    /// Renders `source`, then requires the rendering to settle to the very same text when evaluated again
    /// (FOOP-36 §2 Properties 1 and 2). Returns the first rendering for the caller's own assertions.
    fn render_and_require_stable(source: &str) -> String {
        let first = evaluate_and_render_program(source);
        let second = evaluate_and_render_program(&first);
        assert_eq!(second, first, "rendering drifted for {source}");
        first
    }

    /// Corpus bug (`foop/37/u16_fibonacci.foo`): a search suffix binds tighter than concatenation, so
    /// `{3; 4} a$` is `{3; 4} (a$)` — the tail of `a`, concatenated — and not the source's
    /// `({3, 4} a)$`, the tail of the concatenation. A concatenation still written as a concatenation must
    /// keep its parentheses when it anchors a search. Stability alone cannot see this (the wrong text
    /// re-renders to itself), so the source is written in the renderer's own layout and the rendering
    /// must reproduce it exactly.
    #[test]
    fn foolish_concatenation_anchoring_a_search_keeps_its_parentheses() {
        // Under `<<…>>` nothing is stepped, so every anchor is still written; the second statement is the
        // corpus shape, two such searches as the operands of one operator.
        let source = "{\n  a = {\n    x = 1\n  };\n  \
                      r = <<({3; 4} a)$ + 1>>;\n  \
                      fib = <<({n = n - 1} fib)$ + ({n = n - 2} fib)$>>;\n  \
                      nested = <<(({1} a)$ b)$>>;\n  \
                      tailward = <<(f`g`a)^>>;\n  \
                      seek = <<({3; 4} a)#1>>;\n  \
                      chained = <<({3; 4} a)$&#1>>\n}";
        let rendered = render_and_require_stable(source);
        assert_eq!(rendered, source);
    }

    /// The same rule for the suffixes whose pattern text cannot sit under `<<…>>` (a regexp pattern reads
    /// on through `>>`): name searches both ways, the dot form, and a name-and-value search. Missing names
    /// keep each concatenation unmerged, so it is still written as a concatenation when it is rendered.
    #[test]
    fn foolish_unmerged_concatenation_anchor_is_parenthesized_for_every_search_suffix() {
        let rendered = render_and_require_stable(
            "{forward = (m1 m2)~x; backward = (m1 m2)?x; dot = (m1 m2).x; valued = (m1 m2)~x=1; \
              seek = (m1 m2)#1; contexted = (m1 m2)$&?x; operands = (m1`m2)^ + (m1 m2)$;}",
        );
        for expected in [
            "forward = (m1 m2)~x;",
            "backward = (m1 m2)?x;",
            "dot = (m1 m2)?x;",
            "valued = (m1 m2)~x=1;",
            "seek = (m1 m2)#1;",
            "contexted = (m1 m2)$&?x;",
            "operands = (m1`m2)^ + (m1 m2)$",
        ] {
            assert!(
                rendered.contains(expected),
                "expected `{expected}` in:\n{rendered}"
            );
        }
    }

    /// An operator binds looser than a search suffix as well: `p + q$` is `p + (q$)` and `-p$` is
    /// `-(p$)`. A negative VALUE is the same case — the lexer has no negative literal, so `-3` is a unary
    /// operator applied to `3`.
    #[test]
    fn foolish_operator_anchoring_a_search_keeps_its_parentheses() {
        let rendered = render_and_require_stable(
            "{binary = <<(p + q)$>>; unary = <<(-p)$>>; unsettled = (p + q)$ + 1; \
              negative = (1 - 4)$ + 1;}",
        );
        for expected in [
            "binary = <<(p + q)$>>;",
            "unary = <<(-p)$>>;",
            "unsettled = (p + q)$ + 1;",
            "negative = (-3)$ + 1",
        ] {
            assert!(
                rendered.contains(expected),
                "expected `{expected}` in:\n{rendered}"
            );
        }
    }

    /// The other direction: parentheses appear ONLY where the anchor is written as a concatenation or an
    /// operator. A merged concatenation is written as the brane it became, a conclusive operator as its
    /// value, and the attached spelling (`name =$ anchor`, FOOP-75) replays its suffix against the whole
    /// right-hand side — none of those needs, or may gain, parentheses.
    #[test]
    fn foolish_search_anchor_gains_no_parentheses_it_does_not_need() {
        let rendered = render_and_require_stable(
            "{a = {x = 1}; merged = ({3, 4} a)#7 + 1; value = (3 + 4)$ + 1; \
              concat = (m1 m2)$; operator = (p + q)$; brane = {1, 2}#7 + 1; \
              name = a#7 + 1; chain = a^#7 + 1; stay = << <a>$>>;}",
        );
        for expected in [
            "merged = {3; 4; x = 1}#7 + 1;",
            "value = 7$ + 1;",
            "concat =$ m1 m2;",
            "operator =$ p + q;",
            "brane = {1; 2}#7 + 1;",
            "name = a#7 + 1;",
            "chain = a^#7 + 1;",
            "stay = << <a>$>>",
        ] {
            assert!(
                rendered.contains(expected),
                "expected `{expected}` in:\n{rendered}"
            );
        }
    }

    /// Corpus bug (`misc/concat_sf_f_more.foo`): an SF (`<...>`) whose interior itself starts or ends with
    /// `<`/`>` (from a directly nested `<<...>>` or `<...>`) must not let its own delimiter fuse with the
    /// interior's — the lexer greedily reads two adjacent `>` characters as one `GtGt` token (and two
    /// adjacent `<` as one `LtLt`), which breaks whichever wrapper expected a single-character close. A
    /// single space at the boundary prevents the fusion without changing what either wrapper reads as.
    #[test]
    fn foolish_stay_wrappers_insert_a_space_to_avoid_delimiter_fusion() {
        let source = "{a=1;b=2;c=3; f2={b= <a + <<b>> + <c> >;}; }";
        let (storage, program) = evaluated_program(source);
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            !rendered.contains(">>>") && !rendered.contains("<<<"),
            "adjacent SF/SFF delimiters must never fuse into a longer run: {rendered}"
        );
        compose_program_with_system(&mut FVMStorage::new(), &rendered)
            .unwrap_or_else(|e| panic!("nested SF/SFF wrappers must remain parseable: {e:?}\n{rendered}"));
    }

    /// Corpus bugs (`foop/42/…hfs.foo`, `foop/62/anchored_search_suite.foo`): per FOOP-75 §6.1 (current,
    /// unimplemented §6.2), a parenthesized regexp pattern like `~(x)` is stored by the PARSER with its
    /// parens included (`pattern == "(x)"`), not stripped. Rendering must write that pattern back exactly
    /// as stored — wrapping it in a SECOND layer of parens (`?((x))`) is not disambiguation, it produces a
    /// stray unmatched `)` the parser cannot place.
    #[test]
    fn foolish_search_does_not_double_wrap_an_already_parenthesized_pattern() {
        let source = "{hw = {hello=1;world=2;};how_is_not = hw?(ho);}";
        let (storage, program) = evaluated_program(source);
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            !rendered.contains("?((") && !rendered.contains("~(("),
            "an already-parenthesized pattern must not gain a second wrapping layer: {rendered}"
        );
        compose_program_with_system(&mut FVMStorage::new(), &rendered).unwrap_or_else(|e| {
            panic!("a parenthesized-pattern search must remain parseable: {e:?}\n{rendered}")
        });
    }

    /// FOOP-75 §4.1 "transparency when settled", enforced for the ATTACHED form too. `first = data#0` and
    /// `second = data#1` are the same shape of statement and both resolve, so both must render their VALUE
    /// — not the attached form `first =^ data`, which would read as an unresolved search for a statement
    /// that had in fact settled Constant, losing the `10` while its neighbour rendered `20`.
    #[test]
    fn foolish_settled_head_tail_renders_its_value_not_the_attached_form() {
        let (storage, program) =
            evaluated_program("{data = {a=10; b=20; c=30}; first = data#0; second = data#1;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("first = 10") && rendered.contains("second = 20"),
            "both resolved index statements must render their values: {rendered}"
        );
        assert!(
            !rendered.contains("=^ data"),
            "a settled head index must NOT render in the attached search form: {rendered}"
        );

        // The attached form is still correct where the search did NOT settle.
        let (storage, program) = evaluated_program("{empty = {}; result = empty#0;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("result =^ empty"),
            "an UNsettled head index keeps the attached form: {rendered}"
        );
    }

    /// §5.2: NK reverts to the written expression EXCEPT when the NK result is a BRANE, which renders its
    /// contents instead. A brane's NK is a rollup — here only `c` is unresolvable, while `d`/`e` resolved —
    /// so reverting `f` to `#-1` would hide both the structure the search found and the members that did
    /// resolve. Per §4.0 the rendered brane's own opening line stays bare.
    #[test]
    fn foolish_nk_brane_result_renders_the_brane_not_the_written_search() {
        let (storage, program) = evaluated_program("{a = 1; b = {c = 1/0; d = 2; e = 1/0}; f = #-1;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("f = {"),
            "an NK result that is a brane must render the brane: {rendered}"
        );
        assert!(
            !rendered.contains("f = #-1"),
            "it must NOT revert to the written search: {rendered}"
        );
        assert!(
            !rendered.contains("f = {  !!"),
            "the rendered brane's opening line stays bare (§4.0): {rendered}"
        );
        // A SCALAR NK still reverts — the written form is the information.
        assert_foolish_body("{x=1/0;}", 0, "1 / 0  !! NK: DIV-BY-ZERO: division by zero");
    }

    /// The COMPANION to the test above, pinning the one case where a node's
    /// own NK and its result's state DISAGREE — and therefore the one case
    /// where §5.2's brane exception must NOT fire.
    ///
    /// FOOP-86 §6.2 route 3: `D = A` recoordinates `A` into a brane that
    /// already defines `'C` differently. The search FOUND `A` — its
    /// `ubc_children[0]` is a perfectly good `Independent` brane — but
    /// COORDINATING it in failed, so the SEARCH settles NK while its result
    /// stays conclusive.
    ///
    /// Rendering the result here would print a coordination that never
    /// happened, so the statement reverts to its written `A` and is
    /// annotated. Contrast the rollup above (`f = #-1`), whose result is
    /// ITSELF NK and which therefore DOES render its brane.
    ///
    /// The NYES alone carries the failure: `ubc_children[0]` must NOT be overwritten with a
    /// synthetic `Nk` node, which would destroy the true record of what the search found and disturb
    /// the FoolRefFir two-child invariant. The distinction lives at the render site, and this test
    /// catches either half regressing.
    #[test]
    fn foolish_node_nk_with_conclusive_result_reverts_to_written_form() {
        let (storage, program) = evaluated_program("{A={'C=1}, B={'C=2, D=A}}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("D = A  !! NK: 'C already defined in context"),
            "route 3 reverts to the written search and says why: {rendered}"
        );
        assert!(
            !rendered.contains("D = {"),
            "it must NOT print the brane it failed to coordinate in: {rendered}"
        );
        // The receiving brane is untouched, and `A` itself is still good.
        assert!(
            rendered.contains("'C = 2"),
            "the receiving brane keeps stepping: {rendered}"
        );
    }

    /// A combined NAME-AND-VALUE search (`a~tmp_.*=10`) is an atomic conjunctive operator (AGENTS.md
    /// §Searches: both gates tested together on each candidate), so the name half must survive rendering.
    /// It did not: `canonical_name_pattern` returns None for a pattern containing regexp metacharacters,
    /// and the value-search branch turned that None into an empty string, silently rendering `a~tmp_.*=10`
    /// as `a~=10` — a DIFFERENT search. Caught reviewing foop/23/value_search_name_and_value against its
    /// old-suite baseline.
    #[test]
    fn foolish_name_and_value_search_keeps_its_regexp_name_pattern() {
        let (storage, program) =
            evaluated_program("{a = {tmp_a = 4; size = 10; tmp_b = 7;}; none = a~tmp_.*=10;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("a~tmpˍ.*=10"),
            "the name half of a name-and-value search must survive: {rendered}"
        );
        assert!(
            !rendered.contains("a~=10"),
            "dropping the name gate renders a different search: {rendered}"
        );
        compose_program_with_system(&mut FVMStorage::new(), &rendered)
            .expect("name-and-value rendering remains parseable Foolish");

        // A PURE value search still renders with no name gate.
        let (storage, program) = evaluated_program("{b = {x = 5;}; hit = b?=5;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            !rendered.contains("?.*="),
            "a pure value search must not gain a spurious `.*` name gate: {rendered}"
        );
    }

    /// The warning configuration (§4.1.1) and its conventional default: warn about what is ABNORMAL or
    /// UNKNOWABLE, stay quiet about what is ORDINARY. A non-brane NK is announced; WOCONSTANIC, ECONSTANIC
    /// and a brane's own rollup NK are not, unless asked for.
    #[test]
    fn foolish_warning_switches_govern_each_annotation_kind() {
        let verbose = SequenceOptions {
            warnings: SequenceWarnings::verbose(),
            ..SequenceOptions::default()
        };
        let silent = SequenceOptions {
            warnings: SequenceWarnings::silent(),
            ..SequenceOptions::default()
        };

        // ECONSTANIC: ordinary, so quiet by default and shown when asked.
        let (storage, program) = evaluated_program("{r=missing;}");
        assert!(
            !Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish).contains("ECONSTANIC"),
            "ECONSTANIC is ordinary and must be quiet by default"
        );
        assert!(
            Ubca2Sequencer::format_with(&storage, program, &verbose).contains("ECONSTANIC"),
            "verbose must show ECONSTANIC"
        );

        // Non-brane NK: unknowable, so announced by default.
        let (storage, program) = evaluated_program("{x=1/0;}");
        assert!(
            Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish).contains("!! NK: DIV-BY-ZERO"),
            "a non-brane NK must be announced by default"
        );
        assert!(
            !Ubca2Sequencer::format_with(&storage, program, &silent).contains("!!"),
            "silent must emit no warning at all"
        );

        // A brane with NK MEMBERS is not itself NK, so it has no brane-level NK to announce --
        // under either switch. There is no "rollup NK" any more: FOOP-94 (as amended by the human
        // 2026-09-23) makes a brane NK if and only if it contains an unsteppable statement, so
        // brane NK records a run-time error rather than rolling up member states. This block
        // formerly asserted that a rollup NK was quiet by default and SHOWN under verbose; the
        // second half is now unsatisfiable by design, and the first holds for a stronger reason.
        let (storage, program) = evaluated_program("{a = 1; b = {c = 1/0; d = 2; e = 1/0}; f = #-1;}");
        for (label, rendered) in [
            (
                "default",
                Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish),
            ),
            (
                "verbose",
                Ubca2Sequencer::format_with(&storage, program, &verbose),
            ),
        ] {
            assert!(
                !rendered.contains("f = {  !!"),
                "{label}: a brane with NK members is not NK, so it has no brane-level annotation"
            );
            assert!(
                rendered.contains("c = 1 / 0;  !! NK:"),
                "{label}: the NK MEMBER still carries its own annotation -- the information is not \
                 lost, it sits where it belongs"
            );
        }

        // The brane-level NK annotation still exists, for the one thing that still sets it: an
        // unsteppable statement. Quiet by default, shown under verbose, exactly as before.
        let (storage, program) = evaluated_program("{u = {'K = ⬤; 'K = 3;}; z = 2;}");
        assert!(
            Ubca2Sequencer::format_with(&storage, program, &verbose).contains("!! NK:"),
            "verbose must still show an UNSTEPPABLE brane's NK -- that is a run-time error, not a \
             rollup"
        );
    }

    /// The step-cap alarm is a WHOLE-PROGRAM finding, so it goes on its own line ABOVE the program
    /// rather than trailing the root brane's `{`, and is phrased for a human reader rather than as
    /// the raw `step budget exhausted` alarm string.
    #[test]
    fn foolish_iteration_excess_is_a_banner_line_above_the_program() {
        let (storage, roots) = crate::UbcaEvaluator
            .evaluate_arena("{\n  f1 = { f1 }\n  stuck = f1;\n}")
            .expect("evaluation returns an alarm-bearing FIR");
        let rendered = Ubca2Sequencer::format(&storage, roots[0], SequenceMode::Foolish);
        assert!(
            rendered.starts_with(
                "!! This Foolish program did not complete stepping within the step budget !!\n{"
            ),
            "the alarm must be its own line above the program: {rendered}"
        );

        let silent = SequenceOptions {
            warnings: SequenceWarnings {
                warn_iteration_excess: false,
                ..SequenceWarnings::default()
            },
            ..SequenceOptions::default()
        };
        assert!(
            !Ubca2Sequencer::format_with(&storage, roots[0], &silent).contains("did not complete"),
            "warn_iteration_excess: false must drop the banner"
        );
    }

    /// An UNMERGED concatenation joins its elements with a SPACE. Joining
    /// with nothing fuses bare identifiers — `f1` and `f2` become the single
    /// identifier `f1f2` — which DESTROYS an element: the rendering
    /// re-parses as a 2-element concatenation where the source had 3.
    ///
    /// The round-trip test cannot catch this, because the fused text
    /// re-renders to itself stably: it is consistently wrong, so Property 2
    /// holds while the meaning has changed. Found by reading
    /// `misc/concat_sf_f_more` during the Phase 6 review, and confirmed by
    /// counting `foolish_children` on the re-parsed program.
    #[test]
    fn foolish_unmerged_concatenation_separates_its_elements() {
        let (storage, program) = evaluated_program("{f1={p=1};f2={q=2};f3={r=3};o = f1 <f2> <<f3>>;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("o = f1 <f2> <<f3>>"),
            "elements must be space-separated, and each element's SOURCE-WRITTEN SF/SFF marker \
             put back from ConcatRenderingAid: {rendered}"
        );
        assert!(
            !rendered.contains("f1f2"),
            "adjacent bare identifiers must not fuse into one: {rendered}"
        );

        // The element COUNT must survive the round trip — this is the check that actually pins the meaning.
        let (storage2, program2) = evaluated_program(&rendered);
        let cursor2 = FirCursor::new(program2, &storage2);
        let last = cursor2
            .stmt_at(cursor2.stmt_count().unwrap_or(0) - 1)
            .expect("program has statements");
        let body = FirCursor::new(last, &storage2)
            .foolish_children()
            .first()
            .copied()
            .expect("statement has a body");
        assert_eq!(
            FirCursor::new(body, &storage2).foolish_children().len(),
            3,
            "the re-parsed concatenation must keep all 3 elements: {rendered}"
        );
    }

    /// `ConcatRenderingAid` (FOOP-36 N1, concatenation-only): the compiler SYNTHESIZES a StayFoolish around
    /// a bare concatenation element, so the FIR alone cannot tell `f2` from `<f2>`. The aid records which
    /// elements wrote their marker, and the renderer puts back exactly those — no more (it must not mark
    /// elements written bare) and no fewer.
    #[test]
    fn foolish_concat_rendering_aid_restores_only_source_written_markers() {
        // Bare elements stay bare — the aid is empty, so nothing is added. Note this must be an UNMERGED
        // concatenation: a merged one is conclusive and renders its VALUE, so no element is written at all.
        let (storage, program) = evaluated_program("{o = missing_a missing_b;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("o = missingˍa missingˍb"),
            "elements written bare must render bare: {rendered}"
        );
        assert!(
            !rendered.contains('<'),
            "no marker may be invented for a bare element: {rendered}"
        );

        // Mixed: only the marked ones come back, with the right marker each.
        let (storage, program) = evaluated_program("{f1={p=1};f2={q=2};f3={r=3};o = f1 <f2> <<f3>>;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("o = f1 <f2> <<f3>>"),
            "each element's own source marker must be restored: {rendered}"
        );
    }

    /// §N4.a (§2 Property 3): a creation value with NO null-characterized
    /// name must NOT collapse to `⬤`. `⬤` is a creation EXPRESSION, so
    /// re-parsing it makes a BRAND-NEW creation — a reference would become a
    /// fresh creation and one shared creation would become two.
    ///
    /// Asserts the REFERENTIAL property, not merely the text, using FOOP-33's
    /// no-rename rule: naming an already-named creation a second time is
    /// refused, so `'x = alias` renders `'x = 'n` when `alias` REFERENCES
    /// `'n`'s creation, and `'x = ⬤` when `alias` is a fresh one. That is the
    /// difference the old rendering silently introduced.
    #[test]
    fn foolish_nameless_creation_value_reverts_to_its_written_expression() {
        // The defect: a search whose result is a NAMELESS creation.
        let (storage, program) = evaluated_program("{a = ⬤; what_was_a = a;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("whatˍwasˍa = a"),
            "a nameless creation value must revert to its written expression: {rendered}"
        );
        assert!(
            !rendered.contains("whatˍwasˍa = ⬤"),
            "rendering ⬤ here would re-parse as a NEW creation: {rendered}"
        );

        // The referential check: reference vs fresh creation must stay
        // distinguishable through the round trip.
        let (storage, program) = evaluated_program("{'n = ⬤; alias = 'n; 'x = alias;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("'x = 'n"),
            "a REFERENCE to a named creation keeps that creation's identity, so FOOP-33's \
             no-rename rule still sees it as already-named: {rendered}"
        );

        // The DEFINING site still renders ⬤ — that is where ⬤ genuinely
        // means "make a creation", and it is correct there.
        assert!(
            rendered.contains("'n = ⬤"),
            "the defining site keeps ⬤: {rendered}"
        );

        // No over-reach: an ordinary conclusive search still collapses.
        let (storage, program) = evaluated_program("{b = {p = 1}; r = b?p;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("r = 1"),
            "a non-creation conclusive result must still render its value: {rendered}"
        );
    }

    /// §N4 (§2 Property 3): a creation renders its null-characterized name
    /// ONLY IF that name is IN CONTEXT at the rendering site — i.e. searching
    /// for it from there lands on THIS creation.
    ///
    /// An original name is NOT unique across branes. Counterexample: the search resolves to A's
    /// `'a`, but B has an `'a` of its own, so rendering the bare name re-resolves to B's — a
    /// DIFFERENT creation node. It parses and round-trips stably while pointing at the wrong object,
    /// which is exactly what Properties 1 and 2 cannot catch.
    #[test]
    fn foolish_creation_name_renders_only_when_that_name_is_in_context() {
        // Which creation does the LAST statement of B resolve to?
        let resolves_to_a_tick_a = |src: &str| -> bool {
            let (st, pr) = evaluated_program(src);
            let root = FirCursor::new(pr, &st);
            let a_brane = FirCursor::new(root.stmt_at(0).unwrap(), &st).foolish_children()[0];
            let a_tick =
                FirCursor::new(FirCursor::new(a_brane, &st).stmt_at(0).unwrap(), &st).foolish_children()[0];
            let b_brane = FirCursor::new(root.stmt_at(1).unwrap(), &st).foolish_children()[0];
            let bc = FirCursor::new(b_brane, &st);
            let last = bc.stmt_at(bc.stmt_count().unwrap_or(0) - 1).unwrap();
            let body = FirCursor::new(last, &st).foolish_children()[0];
            FirCursor::new(body, &st)
                .ubc_children()
                .first()
                .map(|&u| u.value(&st))
                == Some(a_tick)
        };

        // SHADOWED: B has its own 'a, so the name is NOT in context for A's.
        let shadowed = "{A = {'a = ⬤; l = 10;}; B = {'a = ⬤; r = A~=10&#-1;};}";
        let (storage, program) = evaluated_program(shadowed);
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            !rendered.contains("r = 'a"),
            "a shadowed original name must NOT be rendered — it would re-resolve to B's own \
             creation: {rendered}"
        );
        assert!(
            resolves_to_a_tick_a(shadowed) && resolves_to_a_tick_a(&rendered),
            "the rendering must resolve to the SAME creation as the original: {rendered}"
        );

        // IN CONTEXT: no shadowing name between the reference and the
        // creation, so the name is safe to render.
        let (storage, program) = evaluated_program("{'n = ⬤; alias = 'n;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("alias = 'n"),
            "an in-context original name still renders: {rendered}"
        );
    }

    /// A line reverted because its name is out of context carries the reason — otherwise the
    /// reversion is indistinguishable from the sequencer failing to resolve the expression.
    ///
    /// The annotation is scoped to the postulation case ONLY: a creation with
    /// no null-characterized name at all has no name to BE out of context,
    /// and annotating every such line would bury the finding that matters.
    #[test]
    fn foolish_out_of_context_creation_name_reversion_is_annotated() {
        let (storage, program) =
            evaluated_program("{A = {'a = ⬤; l = 10;}; B = {'a = ⬤; r = A~=10&#-1;};}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        let reverted = rendered.lines().find(|l| l.contains("r =")).unwrap_or_default();
        assert!(
            reverted.contains("!! This is Foolish because of out-of-context")
                && reverted.contains("Creation Postulation application"),
            "an out-of-context reversion must say why it reverted: {rendered}"
        );

        // A merely-unnamed creation reverts too, but is NOT a postulation
        // problem and must stay unannotated.
        let (storage, program) = evaluated_program("{orig = ⬤; ref = orig;}");
        let rendered = Ubca2Sequencer::format(&storage, program, SequenceMode::Foolish);
        assert!(
            rendered.contains("ref = orig"),
            "an unnamed creation still reverts to its written form: {rendered}"
        );
        assert!(
            !rendered.contains("Creation Postulation"),
            "an unnamed creation has no name to be out of context, so no such \
             annotation belongs on it: {rendered}"
        );

        // The override still wins.
        let opts = SequenceOptions {
            suppress_sequencing_comments: true,
            ..SequenceOptions::default()
        };
        let (storage, program) =
            evaluated_program("{A = {'a = ⬤; l = 10;}; B = {'a = ⬤; r = A~=10&#-1;};}");
        let rendered = Ubca2Sequencer::format_with(&storage, program, &opts);
        assert!(
            !rendered.contains("Creation Postulation"),
            "suppress_sequencing_comments must silence this annotation too: {rendered}"
        );
    }

    /// §5.3: BRANING always reverts to its written form — the §5.2 brane exception does NOT extend to it,
    /// because a BRANING brane is still mid-evaluation and may be self-referential (rendering `{f1 = { f1
    /// }; stuck = f1;}` unrolled ~32 levels before the step cap). It carries `!! BRANING` instead, because
    /// reaching the sequencer still BRANING is abnormal and worth telling the reader.
    #[test]
    fn foolish_braning_reverts_and_is_annotated() {
        let (storage, roots) = crate::UbcaEvaluator
            .evaluate_arena("{\n  f1 = { f1 }\n  stuck = f1;\n}")
            .expect("evaluation returns an alarm-bearing FIR");
        let rendered = Ubca2Sequencer::format(&storage, roots[0], SequenceMode::Foolish);
        assert!(
            rendered.contains("stuck = f1  !! BRANING"),
            "a BRANING result reverts to its written form AND is annotated: {rendered}"
        );
        assert!(
            !rendered.contains("stuck = {"),
            "a BRANING result must NOT render as a brane — it may be self-referential \
             and unroll: {rendered}"
        );
    }
}
