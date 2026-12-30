use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOperator {
    Head,          // ^
    Tail,          // $
    RegexpLocal,   // ?
    RegexpForward, // ~
    ValueLocal,    // ?=  (backward value search)
    ValueForward,  // ~=  (forward value search)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignmentOperator {
    Assign, // =
    SF,     // <=>
    SFF,    // <<=>>>
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Astn {
    IntLit(u64),
    UnknownLit, // ???
    Creation,   // ⬤

    Identifier {
        characterizations: Vec<String>,
        id: String,
    },

    Brane {
        characterizations: Vec<String>,
        statements: Vec<Astn>,
    },

    Assignment {
        characterizations: Vec<String>,
        identifier: String,
        operator: AssignmentOperator,
        expr: Box<Astn>,
    },

    BinaryOp {
        op: String,
        left: Box<Astn>,
        right: Box<Astn>,
    },

    UnaryOp {
        op: String,
        expr: Box<Astn>,
    },

    Concatenation {
        elements: Vec<Astn>,
    },

    /// Tail concatenation (backtick chain): `e1`e2`...`en` — flat, n-ary (len >= 2), source order.
    /// Precedence and reversal are resolved in `build_fir` (compiler), not here.
    TailConcatenation {
        elements: Vec<Astn>,
    },

    /// Dot search: anchor.coordinate
    DotSearch {
        anchor: Box<Astn>,
        coordinate: String,
    },

    /// Regex search: anchor?pattern or anchor~pattern. `anchor: None` is the bare unanchored backward form
    /// (`?pattern`) — searches the current brane (IB), then climbs ancestors (AB), per FOOP-23 Part B /
    /// AGENTS.md "Contextless Anchored Searches" — an unanchored miss settles ECONSTANIC, not NK. There is
    /// no unanchored forward (`~pattern`) form: Foolish cannot look forward in its own brane (FOOP-23
    /// §Specification A.1), so `operator: RegexpForward` always carries `anchor: Some(_)`.
    RegexpSearch {
        anchor: Option<Box<Astn>>,
        operator: SearchOperator,
        pattern: String,
    },

    /// Value search: anchor~=value, anchor?=value, ?=value
    /// Combined: anchor~name=value, anchor?name=value, ?name=value
    ValueSearch {
        anchor: Option<Box<Astn>>,
        forward: bool,
        name_pattern: Option<String>,
        value_pattern: Box<Astn>,
    },

    /// Indexed access: anchor#N or anchor#-N
    Seek {
        anchor: Box<Astn>,
        offset: i32,
    },

    /// Head/tail: anchor^ or anchor$
    HeadTail {
        is_head: bool,
        anchor: Box<Astn>,
    },

    /// Unanchored backward seek: #-N
    UnanchoredSeek {
        offset: i32, // negative value
    },

    /// Upward search: ↑
    UpwardSearch,

    /// SF marker: <expr>
    StayFoolish {
        expr: Box<Astn>,
    },

    /// SFF marker: <<expr>>
    StayFullyFoolish {
        expr: Box<Astn>,
    },

    /// UFM, the Unstay Foolishness Mark: `<<<expr>>>` (FOOP-26 §3; FOOP-37 Part V, draft).
    UnstayFoolish {
        expr: Box<Astn>,
    },

    /// Search to reference (FOOP-37 Part IV): `@expr`. Every unanchored search written beneath is read
    /// by reference. Around an `Assignment` (`@name = e`) it marks the STATEMENT instead: every search
    /// that finds `name` reads it by reference.
    SearchToReference {
        expr: Box<Astn>,
    },

    /// Detachment brane: [...]{...}
    DetachmentBrane {
        statements: Vec<Astn>,
        body: Option<Box<Astn>>,
    },

    /// if-then-elif-else-fi (parsed but rejected at compile time)
    IfExpr {
        condition: Box<Astn>,
        then_body: Box<Astn>,
        elif_clauses: Vec<(Box<Astn>, Box<Astn>)>,
        else_body: Option<Box<Astn>>,
    },

    /// Contexted search: &?name, &~name, &#N, &^, &$, &~=v, &?=v
    ContextedSearch {
        inner: Box<Astn>,
    },

    /// Deferred/not yet implemented
    NotImplemented(String),
}

impl Astn {
    /// The height of this tree in nodes (a leaf is 1), stopping early once it passes `cap`.
    ///
    /// Returns `cap + 1` for any tree taller than `cap`. Iterative, so the depth of the tree cannot
    /// overflow the native stack: the parser calls this on trees it has just built, whose height is not yet
    /// known to be safe for the recursive passes (FOOP-37 §11).
    pub fn height_up_to(&self, cap: usize) -> usize {
        let mut tallest = 0;
        let mut pending = vec![(self, 1usize)];
        while let Some((node, height)) = pending.pop() {
            tallest = tallest.max(height);
            if tallest > cap {
                return cap + 1;
            }
            node.for_each_child(|child| pending.push((child, height + 1)));
        }
        tallest
    }

    /// Calls `visit` on every direct child. Exhaustive on purpose: a new variant must say what it holds.
    fn for_each_child<'a>(&'a self, mut visit: impl FnMut(&'a Astn)) {
        match self {
            Astn::IntLit(_)
            | Astn::UnknownLit
            | Astn::Creation
            | Astn::Identifier { .. }
            | Astn::UnanchoredSeek { .. }
            | Astn::UpwardSearch
            | Astn::NotImplemented(_) => {}
            Astn::Brane { statements, .. } => statements.iter().for_each(visit),
            Astn::Concatenation { elements } | Astn::TailConcatenation { elements } => {
                elements.iter().for_each(visit);
            }
            Astn::Assignment { expr, .. }
            | Astn::UnaryOp { expr, .. }
            | Astn::StayFoolish { expr }
            | Astn::StayFullyFoolish { expr }
            | Astn::UnstayFoolish { expr }
            | Astn::SearchToReference { expr } => visit(expr),
            Astn::BinaryOp { left, right, .. } => {
                visit(left);
                visit(right);
            }
            Astn::DotSearch { anchor, .. } | Astn::Seek { anchor, .. } | Astn::HeadTail { anchor, .. } => {
                visit(anchor);
            }
            Astn::RegexpSearch { anchor, .. } => anchor.iter().for_each(|a| visit(a)),
            Astn::ValueSearch {
                anchor,
                value_pattern,
                ..
            } => {
                anchor.iter().for_each(|a| visit(a));
                visit(value_pattern);
            }
            Astn::DetachmentBrane { statements, body } => {
                statements.iter().for_each(&mut visit);
                body.iter().for_each(|b| visit(b));
            }
            Astn::IfExpr {
                condition,
                then_body,
                elif_clauses,
                else_body,
            } => {
                visit(condition);
                visit(then_body);
                for (cond, body) in elif_clauses {
                    visit(cond);
                    visit(body);
                }
                else_body.iter().for_each(|b| visit(b));
            }
            Astn::ContextedSearch { inner } => visit(inner),
        }
    }

    pub fn is_constanic(&self) -> bool {
        matches!(self, Astn::IntLit(_) | Astn::UnknownLit)
    }
}

impl fmt::Display for Astn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Astn::IntLit(n) => write!(f, "{}", n),
            Astn::UnknownLit => write!(f, "???"),
            Astn::Creation => write!(f, "\u{2B24}"),
            Astn::Identifier { id, .. } => write!(f, "{}", id),
            Astn::Brane { statements, .. } => {
                write!(f, "{{")?;
                for (i, s) in statements.iter().enumerate() {
                    if i > 0 {
                        write!(f, "; ")?;
                    }
                    write!(f, "{:?}", s)?;
                }
                write!(f, "}}")
            }
            Astn::BinaryOp { op, left, right } => write!(f, "({} {} {})", left, op, right),
            Astn::UnaryOp { op, expr } => write!(f, "{}{}", op, expr),
            Astn::TailConcatenation { elements } => {
                for (i, e) in elements.iter().enumerate() {
                    if i > 0 {
                        write!(f, "`")?;
                    }
                    write!(f, "{}", e)?;
                }
                Ok(())
            }
            _ => write!(f, "{:?}", self),
        }
    }
}
