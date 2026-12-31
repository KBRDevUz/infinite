"""Real headless mode loading on hosted Linux (no user project execution)."""
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = 'fn main() {\nlet value: int = 42;\nprint(value); // comment\n}\n'


def run(argv):
    result = subprocess.run(argv, text=True, capture_output=True, timeout=40)
    if result.returncode:
        raise RuntimeError(f"{argv[0]}: {result.stdout}\n{result.stderr}")


with tempfile.TemporaryDirectory() as directory:
    temp = Path(directory)
    for suffix in ("infy", "infinite"):
        fixture = temp / f"sample.{suffix}"
        fixture.write_text(FIXTURE, encoding="utf-8")
        for command, editor in (("vim", "vim"), ("nvim", "nvim")):
            mode = (ROOT / "Extension" / editor).as_posix()
            script = temp / "check.vim"
            script.write_text(f'''
execute 'set runtimepath^=' . fnameescape('{mode}')
filetype plugin on
syntax on
execute 'edit ' . fnameescape('{fixture.as_posix()}')
call assert_equal('infinite', &filetype)
call assert_equal('infinite', b:current_syntax)
call assert_equal(4, &shiftwidth)
call assert_equal(2, exists(':InfiniteCheck'))
call assert_equal(2, exists(':InfiniteRunOptimized'))
call assert_equal(2, exists(':InfiniteRunIR'))
call assert_equal(2, exists(':InfiniteInspect'))
call assert_equal('infiniteKeyword', synIDattr(synID(1, 1, 1), 'name'))
call assert_equal('infiniteNumber', synIDattr(synID(2, 18, 1), 'name'))
if !empty(v:errors)
  call writefile(v:errors, '{(temp / 'errors').as_posix()}')
  cquit
endif
qa!
''', encoding="utf-8")
            try:
                run([command, "-Nu", "NONE", "-n", "-es", "-S", str(script)])
            except RuntimeError:
                error_file = temp / "errors"
                if error_file.exists():
                    print(error_file.read_text())
                raise
        script = temp / "check.el"
        script.write_text(f"""
(find-file "{fixture.as_posix()}")
(unless (eq major-mode 'infinite-mode) (error "File association failed"))
(font-lock-mode 1)
(font-lock-ensure)
(unless (eq (get-text-property (point-min) 'face) 'font-lock-keyword-face)
  (error "Keyword fontification failed"))
(goto-char (point-min))
(forward-line 1)
(infinite-indent-line)
(unless (= (current-indentation) 4) (error "Indentation failed"))
(unless (eq (local-key-binding (kbd "C-c C-c")) 'infinite-check)
  (error "Check binding failed"))
(unless (fboundp 'infinite-run-optimized) (error "Optimized run missing"))
(unless (and (fboundp 'infinite-run-ir) (fboundp 'infinite-inspect)) (error "IR tools missing"))
(set-buffer-modified-p nil)
""", encoding="utf-8")
        run(["emacs", "-Q", "--batch", "-l", str(ROOT / "Extension/emacs/infinite-mode.el"), "-l", str(script)])
print("Vim, Neovim and Emacs loaded both INFINITE source extensions, highlighting and explicit commands.")
