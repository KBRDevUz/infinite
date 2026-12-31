;;; infinite-mode.el --- INFINITE syntax mode -*- lexical-binding: t; -*-
;; SPDX-License-Identifier: MIT
(require 'compile)
(require 'imenu)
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
    (,(regexp-opt '("true" "false") 'symbols) . font-lock-constant-face)
    ("\\_<fn[ \t]+\\([[:word:]_]+\\)" 1 font-lock-function-name-face)
    ("\\_<\\(?:class\\|record\\)[ \t]+\\([[:word:]_]+\\)" 1 font-lock-type-face)
    ("\\_<[0-9]+\\(?:\\.[0-9]+\\)?\\(?:[eE][+-]?[0-9]+\\)?\\_>" . font-lock-constant-face)))
(defun infinite-indent-line ()
  "Indent by the syntactic delimiter depth, not braces in comments or strings."
  (interactive)
  (let* ((position (- (point-max) (point)))
         (depth (save-excursion (back-to-indentation)
                    (max 0 (- (car (syntax-ppss))
                              (if (looking-at-p "[]})]") 1 0))))))
    (indent-line-to (* 4 depth))
    (when (> (- (point-max) position) (point))
      (goto-char (- (point-max) position)))))
(defun infinite-command (mode)
  "Explicitly invoke MODE for the saved local file."
  (unless (and buffer-file-name (not (file-remote-p buffer-file-name))
               (not (buffer-modified-p)))
    (user-error "Save a local INFINITE source file first"))
  (unless (executable-find "inf") (user-error "INFINITE CLI not found on PATH"))
  (compilation-start (concat "inf " mode " " (shell-quote-argument buffer-file-name))))
(defun infinite-check () (interactive) (infinite-command "check"))
(defun infinite-run () (interactive) (infinite-command "run"))
(defun infinite-run-optimized () (interactive) (infinite-command "run-opt"))
(defun infinite-run-ir () (interactive) (infinite-command "run-ir"))
(defun infinite-inspect () (interactive) (infinite-command "inspect"))

;;;###autoload
(define-derived-mode infinite-mode prog-mode "INFINITE"
  :syntax-table infinite-mode-syntax-table
  (setq-local font-lock-defaults '(infinite-font-lock))
  (setq-local comment-start "// ")
  (setq-local comment-end "")
  (setq-local tab-width 4)
  (setq-local indent-tabs-mode nil)
  (setq-local indent-line-function #'infinite-indent-line)
  (setq-local imenu-generic-expression
              '(("Functions" "^[ \t]*fn[ \t]+\\([[:word:]_]+\\)" 1)
                ("Types" "^[ \t]*\\(?:class\\|record\\)[ \t]+\\([[:word:]_]+\\)" 1)))
  (local-set-key (kbd "C-c C-c") #'infinite-check)
  (local-set-key (kbd "C-c C-r") #'infinite-run))
;;;###autoload
(add-to-list 'auto-mode-alist '("\\.infy\\'" . infinite-mode))
(add-to-list 'auto-mode-alist '("\\.infinite\\'" . infinite-mode))
(provide 'infinite-mode)
;;; infinite-mode.el ends here
