# Semantic Analysis — Symbols & Symbol Table

This folder is the start of the **semantic analysis** stage of the Zara compiler. Its current focus is on **symbols** and **symbol table creation**: tracking declared identifiers, their types, values, and source locations so later passes can resolve names, check types, and detect errors such as duplicate declarations or uses of undeclared symbols.

## Files

| File | Purpose |
|------|---------|
| `mod.rs` | Module declaration. Exposes `symbol` and `symbol_table` and re-exports their public items. |
| `symbol.rs` | Defines the `Value` enum (`Int`, `Float`, `String`) and the `SymbolInfo` struct, which associates a symbol with its data type, optional value, and source-code `Location`. |
| `symbolTable.rs` | Defines `SymbolTable`, a flat `HashMap`-based table with `add`, `update`, `search`, and `retrieve` operations. Duplicate names are rejected on `add`. Includes an inline unit-test module. |

## What works so far

- Declaring/storing a symbol's name, type, optional literal value, and location.
- Adding a new symbol (rejected if the name already exists).
- Updating an existing symbol's info.
- Searching for a symbol by name.
- Retrieving a symbol's `SymbolInfo` by name.
- A basic unit test covering `add` and `search`.

## Expected future updates

The following are the updates I plan to add to this folder:

1. **Scoping / symbol table stack** — Replace the single flat map with a stack of scopes (global, function, block) so symbols resolve in the correct lexical scope and inner scopes can shadow outer ones. Add `enter_scope`, `exit_scope`, and scope-aware lookup that searches from innermost to outermost.
2. **Symbol kinds** — Distinguish between variables, functions, structs, and parameters (e.g. an enum `SymbolKind`) since each needs different semantic treatment downstream.
3. **Duplicate declaration errors** — Instead of silently returning `false`, produce a diagnostic with the symbol's location (and the previous declaration's location) so the user can see both definitions.
4. **Integration with the parser/AST** — Hook the symbol table into the AST walker so declarations (variables, functions, parameters) are inserted as they are encountered, and references are resolved against it.
5. **Type checking support** — Use stored `data_type` and `Value` to verify assignments, expressions, and return types match.
6. **Constancy/mutability tracking** — Track whether a symbol is `const` or `mutable` and reject assignments to constants.
7. **Symbol table dump/debug utilities** — A method to print all symbols (and scopes) for debugging the semantic analysis phase.

