;;; zara-mode.el --- Major mode for the Zara programming language -*- lexical-binding: t; -*-

;; Author: Zara contributors
;; Keywords: languages
;; Package-Requires: ((emacs "24.4"))

;;; Commentary:

;; Syntax highlighting for Zara.  Add this directory to `load-path' and
;; require `zara-mode'.  Files ending in `.zara' are opened in this mode.

;;; Code:

(defvar zara-mode-syntax-table
  (let ((table (make-syntax-table prog-mode-syntax-table)))
    (modify-syntax-entry ?_ "_" table)
    (modify-syntax-entry ?/ ". 124b" table)
    (modify-syntax-entry ?* ". 23" table)
    (modify-syntax-entry ?\n "> b" table)
    (modify-syntax-entry ?\" "\"" table)
    table)
  "Syntax table for `zara-mode'.")

(defconst zara-declaration-keywords
  '("fn" "class" "archetype" "impl" "extends" "alias"))

(defconst zara-control-keywords
  '("if" "else" "for" "while" "return" "new" "dynamic_cast"))

(defconst zara-type-keywords
  '("void" "int" "float" "string"))

(defconst zara-font-lock-keywords
  `((,(regexp-opt zara-declaration-keywords 'symbols)
     0 font-lock-keyword-face)
    (,(regexp-opt zara-control-keywords 'symbols)
     0 font-lock-keyword-face)
    (,(regexp-opt zara-type-keywords 'symbols)
     0 font-lock-type-face)
    ("\\_<self\\_>" 0 font-lock-variable-name-face)
    ("\\_<\\(fn\\)\\s-+\\(?:[[:alpha:]_][[:alnum:]_]*\\s-*\\*?\\s-+\\)\\([[:alpha:]_][[:alnum:]_]*\\)"
     (1 font-lock-keyword-face)
     (2 font-lock-function-name-face))
    ("\\_<[[:upper:]][[:alnum:]_]*\\_>" 0 font-lock-type-face)
    ("\\_<[0-9]+\\.[0-9]+\\_>" 0 font-lock-constant-face)
    ("\\_<[0-9]+\\_>" 0 font-lock-constant-face))
  "Font-lock keywords for `zara-mode'.")

;;;###autoload
(define-derived-mode zara-mode prog-mode "Zara"
  "Major mode for editing Zara source files."
  :syntax-table zara-mode-syntax-table
  (setq-local comment-start "//")
  (setq-local comment-end "")
  (setq-local comment-start-skip "//+\\s-*")
  (setq-local font-lock-defaults '(zara-font-lock-keywords)))

;;;###autoload
(add-to-list 'auto-mode-alist '("\\.zara\\'" . zara-mode))

(provide 'zara-mode)

;;; zara-mode.el ends here
