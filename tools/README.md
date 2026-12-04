# Zara editor support

Syntax highlighting and basic editor integration for the Zara programming
language.

| Editor | Directory | Format |
| --- | --- | --- |
| VS Code | `vscode/` | TextMate grammar |
| Vim / Neovim | `vim/` | Vim syntax file |
| Emacs | `emacs/` | Major mode |
| Sublime Text | `sublime/` | `.sublime-syntax` |

The definitions cover the language as described in
[`examples/zara.ebnf`](../examples/zara.ebnf): keywords, declarations, built-in
types, named types, functions, strings, numbers, comments, operators, blocks,
`if`/`else`, and one-line function bodies.

## VS Code

Copy or symlink `vscode/` into your VS Code extensions directory, or package it
with [`vsce`](https://github.com/microsoft/vscode-vsce):

```sh
cd tools/vscode
npx @vscode/vsce package
code --install-extension zara-language-0.1.0.vsix
```

## Vim / Neovim

Copy the contents of `vim/` into your Vim runtime directory:

```sh
cp -r tools/vim/* ~/.vim/
```

For Neovim:

```sh
cp -r tools/vim/* ~/.config/nvim/
```

`*.zara` files are detected automatically through `ftdetect/zara.vim`.

## Emacs

Add `tools/emacs/` to your `load-path` and require the mode:

```elisp
(add-to-list 'load-path "/path/to/zara/tools/emacs")
(require 'zara-mode)
```

`*.zara` files are associated with `zara-mode` automatically.

## Sublime Text

Copy `sublime/Zara.sublime-syntax` into your Sublime Text `Packages/User`
directory:

```sh
cp tools/sublime/Zara.sublime-syntax "$HOME/.config/sublime-text/Packages/User/"
```

## Adding another editor

Keep editor-specific files inside their own subdirectory under `tools/` and add
the editor to the table above.
