;;; infinite-mode.el --- INFINITE syntax mode -*- lexical-binding: t; -*-
;; SPDX-License-Identifier: MIT
(require 'prog-mode)
(defvar infinite-mode-syntax-table
  (let ((table (make-syntax-table)))
    (modify-syntax-entry ?/ ". 124b" table)
    (modify-syntax-entry ?\n "> b" table)
    (modify-syntax-entry ?\" "\"" table)
    (modify-syntax-entry ?_ "w" table)
    table))
(defconst infinite-font-lock
  `((,(regexp-opt '("fn" "let" "mut" "move" "return" "if" "else" "while" "class" "record" "try" "catch" "throw" "print") 'symbols) . font-lock-keyword-face)
    (,(regexp-opt '("int" "float" "bool" "string" "floats" "bigint" "decimal" "matrix" "rational" "complex" "array" "unit") 'symbols) . font-lock-type-face)
    (,(regexp-opt '("true" "false") 'symbols) . font-lock-constant-face)))
;;;###autoload
(define-derived-mode infinite-mode prog-mode "INFINITE"
  :syntax-table infinite-mode-syntax-table
  (setq-local font-lock-defaults '(infinite-font-lock))
  (setq-local comment-start "// ")
  (setq-local comment-end "")
  (setq-local tab-width 4)
  (setq-local indent-tabs-mode nil))
;;;###autoload
(add-to-list 'auto-mode-alist '("\\.infy\\'" . infinite-mode))
(provide 'infinite-mode)
;;; infinite-mode.el ends here

(add-to-list 'auto-mode-alist '("\\.infinite\\'" . infinite-mode))
