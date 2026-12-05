# Zara LR parser — design

## Purpose

Week 4 deliverable: a bottom-up (shift/reduce, LALR(1)) parser for Zara that
supports arithmetic expressions, conditionals, and loops, demonstrates parsing
operations, and documents the conflicts/ambiguities that the grammar resolves.

This parser lives in a **standalone** crate at `lr_parser/`. It does not modify
the root `zara` package or the existing hand-written Pratt parser.

## Baseline

| Item | Value |
| --- | --- |
| Repository | `robotsandandroids/zara-compiler-2026` |
| Base branch | `main` |
| Base commit used while writing this manual | `ee89521` (docs: consolidate grammar into EBNF) |
| Rust toolchain used | `1.100.0`, edition 2024 |
| Parser generator | `rustlr 0.6.7` |
| Parser type | LALR(1) |
| Generation flags | `-zc -trace 3` |

The original Week 4 guide was written against `dfe1e17`. Since then `main` added
`string` and `alias` tokens, type aliases, pointer types in the old Pratt
parser, an EBNF grammar, and language tooling. This design and grammar account
for those changes.

## Pipeline

```text
.zara source
  -> existing src/frontend/lexer/mod.rs   (reused with #[path], not edited)
  -> ZaraTokenizer bridge                 (maps TokenKind to grammar terminals)
  -> rustlr-generated LALR(1) parser      (zara_lrparser.rs)
  -> Ast                                  (lr_parser/src/ast.rs)
```

The existing lexer is compiled into this binary with:

```rust
#[path = "../../src/frontend/lexer/mod.rs"]
mod lexer;
```

No lexer, token, AST, parser, example, README, or CI file from the root project
is copied or edited.

## Why a separate crate

The root package is a binary crate. A second binary cannot import the private
`frontend` modules of another binary. The path include solves that without
touching root files. The crate also declares an empty `[workspace]` so Cargo
does not try to fold it into the root workspace (which only lists
`crates/utils`):

```toml
[workspace]
```

## Terminal mapping

The bridge maps the **current** lexer (`ee89521`) to the grammar. Important
changes versus the old guide:

- `string` is now `TokenKind::StringT` (not an identifier).
- `alias` is now `TokenKind::Alias`.
- `if`, `else`, and `do` are still produced as `TokenKind::Ident`, so the bridge
  promotes them to `IF`, `ELSE`, and `DO`.
- Tokens with no grammar productions (`CLASS`, `ARCHETYPE`, `IMPL`, `EXTENDS`,
  `NEW`, `LBRACK`, `RBRACK`, `AMP`, `ILLEGAL`) are declared as terminals so they
  become clean parse errors instead of unknown-symbol failures.

| Lexer `TokenKind` | Grammar terminal | Value |
| --- | --- | --- |
| `Int(String)` | `INT_LIT` | `Ast::Int(i64)` |
| `Float(String)` | `FLOAT_LIT` | `Ast::Float(f64)` |
| `String(String)` | `STRING_LIT` | `Ast::Str(String)` |
| `Ident("if")` | `IF` | `Ast::Empty` |
| `Ident("else")` | `ELSE` | `Ast::Empty` |
| `Ident("do")` | `DO` | `Ast::Empty` |
| `Ident(s)` | `IDENT` | `Ast::Ident(s)` |
| `IntT` | `INT_T` | `Ast::Type("int")` |
| `FloatT` | `FLOAT_T` | `Ast::Type("float")` |
| `StringT` | `STRING_T` | `Ast::Type("string")` |
| `VoidT` | `VOID_T` | `Ast::Type("void")` |
| `Alias` | `ALIAS` | `Ast::Empty` |
| `Fn` | `FN` | `Ast::Empty` |
| `While` | `WHILE` | `Ast::Empty` |
| `For` | `FOR` | `Ast::Empty` |
| `Return` | `RETURN` | `Ast::Empty` |
| `SemiColon` | `SEMI` | `Ast::Empty` |
| `LParen` / `RParen` | `LPAREN` / `RPAREN` | `Ast::Empty` |
| `LBrace` / `RBrace` | `LBRACE` / `RBRACE` | `Ast::Empty` |
| `Equal` / `EqualEqual` | `ASSIGN` / `EQEQ` | `Ast::Empty` |
| `Bang` / `BangEqual` | `NOT` / `NEQ` | `Ast::Empty` |
| `Plus` / `Minus` | `PLUS` / `MINUS` | `Ast::Empty` |
| `Star` / `Slash` | `STAR` / `SLASH` | `Ast::Empty` |
| `Less` / `LessEqual` | `LT` / `LE` | `Ast::Empty` |
| `Greater` / `GreaterEqual` | `GT` / `GE` | `Ast::Empty` |
| `Dot` / `Comma` | `DOT` / `COMMA` | `Ast::Empty` |
| `Illegal(c)` | `ILLEGAL` | `Ast::Str(String)` |
| `Eof` | — | returns `None` |

## Grammar structure

```text
Program     -> DeclList
DeclList    -> DeclList Decl | ε
Decl        -> Function | TypeAlias | Stmt
Stmt        -> Block | VarDecl | Assign | ExprStmt | Return
             | If | While | DoWhile | For
```

Expressions are stratified to encode precedence without precedence tables:

```text
Expr -> CmpExpr -> AddExpr -> MulExpr -> Unary -> Primary
```

- `CmpExpr` handles `> >= < <= == !=`.
- `AddExpr` handles `+ -`.
- `MulExpr` handles `* /`.
- `Unary` handles prefix `-` and `!`.
- `Primary` handles literals, variables, grouping, calls, and field access.

Assignment is a **statement** (`Assign -> IDENT ASSIGN Expr SEMI`), not an
expression. This keeps `int x = y = 1;` invalid.

Dangling `else` is resolved with rustlr precedence declarations:

```text
left IF 100
left ELSE 200
```

Because `ELSE` has the higher precedence, the parser shifts the `else` and binds
it to the nearest unmatched `if`.

## Generation

From the repository root:

```bash
rustlr lr_parser/src/zara_lr.grammar \
  -zc \
  -o lr_parser/src/zara_lrparser.rs \
  -trace 3 > lr_parser/docs/states.txt 2> lr_parser/docs/generator.log
```

`-zc` selects the zero-copy-style parser runtime whose API is:

```rust
let mut parser = zara_lrparser::make_parser();
let ast = parser.parse(&mut tokenizer);
if parser.error_occurred() { /* failure */ }
```

Without `-zc`, rustlr 0.6.7 generates a different runtime (`RetTypeEnum`,
`make_parser(tokenizer)`, `parse()`), which does not match the code in this
crate. Regenerate with `-zc` after editing the grammar.

Semantic actions must be on one line in this grammar (or use rustlr's multiline
`==>` / `<==` form). The old guide's multiline `-->` actions are rejected by
rustlr 0.6.7.

## Known limits

Not part of the Week 4 grammar yet:

- `class`, `archetype`, `impl`, `extends`, and `new`.
- `dynamic_cast` and `self`.
- Arrays, stacks, indexing, and array literals.
- User-defined pointer types such as `Dog *dog;`. The old Pratt parser handles
  these with ad-hoc lookahead. An LALR(1) grammar sees `Dog * dog;` as either a
  pointer declaration or a multiplication expression, so supporting it cleanly
  needs a type-aware grammar or parser support beyond this milestone.

These are deliberate scope limits, not parser bugs. Unsupported tokens are
declared and therefore produce normal parse errors.
