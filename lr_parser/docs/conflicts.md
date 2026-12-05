# Zara LR parser — conflicts and ambiguity report

## 1. Final grammar

Generate the final grammar with:

```bash
rustlr lr_parser/src/zara_lr.grammar \
  -zc \
  -o lr_parser/src/zara_lrparser.rs \
  -trace 3 > lr_parser/docs/states.txt 2> lr_parser/docs/generator.log
```

The final grammar has **no shift/reduce or reduce/reduce conflicts**. Its
`generator.log` only contains "symbol is not reachable" warnings for terminals
that are deliberately reserved for later milestones:

```text
WARNING: The symbol CLASS is not reachable from the grammar's start symbol.
WARNING: The symbol ARCHETYPE is not reachable from the grammar's start symbol.
WARNING: The symbol IMPL is not reachable from the grammar's start symbol.
WARNING: The symbol EXTENDS is not reachable from the grammar's start symbol.
WARNING: The symbol NEW is not reachable from the grammar's start symbol.
WARNING: The symbol LBRACK is not reachable from the grammar's start symbol.
WARNING: The symbol RBRACK is not reachable from the grammar's start symbol.
WARNING: The symbol AMP is not reachable from the grammar's start symbol.
WARNING: The symbol ILLEGAL is not reachable from the grammar's start symbol.
```

Those terminals exist so the bridge can return them and the parser can report a
normal syntax error instead of "unknown symbol".

## 2. Dangling `else`

### The ambiguity

Consider:

```zara
if (x > 0)
    if (x > 5)
        x = 1;
    else
        x = 2;
```

The `else` can attach to the inner `if` or the outer `if`. This is the classic
dangling-else shift/reduce conflict.

### Conflict demonstration

A copy of the grammar with the two precedence lines removed produces:

```text
Shift-Reduce conflict between lookahead ELSE and rule 38 in state 114
not clearly resolved, defaulting to Shift
```

(The state number can change if the grammar changes. Full log:
[`ambiguous_conflicts.log`](ambiguous_conflicts.log).)

### Resolution

The final grammar declares:

```text
left IF 100
left ELSE 200
```

`ELSE` has higher precedence, so the parser shifts instead of reducing the
inner `IfStmt` without an `else`. The `else` therefore binds to the **nearest**
unmatched `if` (the inner one). The AST for `dangling_else_ok.zara` shows the
`else_branch` nested inside the inner `If`.

## 3. Ambiguous arithmetic

### The ambiguity

A flat grammar:

```text
Expr --> Expr PLUS Expr
Expr --> Expr STAR Expr
Expr --> INT_LIT
```

makes `2 + 3 * 4` parse as either `(2 + 3) * 4` or `2 + (3 * 4)`. Generating
that grammar produces four shift/reduce conflicts:

```text
Shift-Reduce conflict between lookahead STAR and rule 0 in state 5
not clearly resolved, defaulting to Shift
Shift-Reduce conflict between lookahead PLUS and rule 0 in state 5
not clearly resolved, defaulting to Shift
Shift-Reduce conflict between lookahead STAR and rule 1 in state 6
not clearly resolved, defaulting to Shift
Shift-Reduce conflict between lookahead PLUS and rule 1 in state 6
not clearly resolved, defaulting to Shift
```

Full log: [`arith_ambiguous_conflicts.log`](arith_ambiguous_conflicts.log).

### Resolution

The real grammar stratifies expressions instead:

```text
Expr -> CmpExpr -> AddExpr -> MulExpr -> Unary -> Primary
```

Because `MulExpr` is nested inside `AddExpr`, `*` and `/` bind more tightly than
`+` and `-`. The AST for `arith_ok.zara` proves the shape:

```text
int a = 2 + 3 * 4;
```

parses as:

```text
Binary(op: "+", left: 2, right: Binary(op: "*", left: 3, right: 4))
```

Stratification is used here instead of operator-precedence declarations because
it makes the intended grouping explicit in the grammar and avoids conflicts
entirely.

## 4. Assignment versus expression

The grammar has both:

```text
AssignCore -> IDENT ASSIGN Expr
Primary    -> IDENT
```

They do not conflict because `ASSIGN` is not in the follow set of an expression:
an expression is never followed by `=` in this grammar. LALR(1) can therefore
shift `ASSIGN` only when starting an assignment statement. This is why
assignment is a statement and why `int x = y = 1;` is rejected.

## 5. Shift/reduce trace for `2 + 3 * 4`

With the stratified grammar the parser performs the following operations:

```text
shift 2
reduce Primary   -> 2
reduce Unary     -> Primary
reduce MulExpr   -> Unary
reduce AddExpr   -> MulExpr
shift +
shift 3
reduce Primary   -> 3
reduce Unary     -> Primary
reduce MulExpr   -> Unary
shift *
shift 4
reduce Primary   -> 4
reduce Unary     -> Primary
reduce MulExpr   -> MulExpr * Unary
reduce AddExpr   -> AddExpr + MulExpr
reduce Expr      -> CmpExpr -> AddExpr (via unit rules)
accept
```

The key operation is `MulExpr -> MulExpr * Unary` reducing **before**
`AddExpr -> AddExpr + MulExpr`. That is bottom-up parsing: the parser shifts
tokens onto the stack and reduces completed right-hand sides until only the
start symbol remains.

## 6. Conflict summary

| Grammar | Conflicts | Resolution |
| --- | --- | --- |
| Final `zara_lr.grammar` | 0 | Stratified expressions + `left IF/ELSE` precedence |
| No dangling-else precedence | 1 shift/reduce on `ELSE` | Default shift; final grammar makes it explicit |
| Flat arithmetic grammar | 4 shift/reduce | Final grammar stratifies `Cmp/Add/Mul/Unary` |
| Assignment vs expression | 0 | `ASSIGN` not in expression follow set |

> The LR parser is bottom-up: it shifts input tokens onto a stack and reduces
> completed right-hand sides to their left-hand side using the generated state
> table. Precedence is encoded in the grammar layers, so `*` and `/` bind more
> tightly than `+` and `-`. The dangling `else` is resolved by precedence so it
> attaches to the nearest unmatched `if`.
