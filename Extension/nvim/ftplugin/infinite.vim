" INFINITE local editing and explicit CLI commands (MIT).
if exists("b:did_ftplugin") | finish | endif
let b:did_ftplugin = 1
setlocal commentstring=//\ %s
setlocal shiftwidth=4 softtabstop=4 expandtab autoindent
setlocal makeprg=inf\ check
setlocal errorformat=error:\ %f:%l:%c:\ %m,error:\ %l:%c:\ %m,%-G%.%#
function! s:InfiniteCommand(mode) abort
  if &modified || empty(expand('%:p'))
    echoerr 'INFINITE: save the source file first'
    return
  endif
  if !executable('inf')
    echoerr 'INFINITE: inf was not found on PATH'
    return
  endif
  " Explicit user command; shell metacharacters in paths are escaped.
  let l:output = system('inf ' . a:mode . ' ' . shellescape(expand('%:p')))
  echo l:output
  if v:shell_error != 0 | echohl ErrorMsg | echom 'INFINITE command failed' | echohl None | endif
endfunction
command! -buffer InfiniteCheck call s:InfiniteCommand('check')
command! -buffer InfiniteRun call s:InfiniteCommand('run')
command! -buffer InfiniteRunOptimized call s:InfiniteCommand('run-opt')
command! -buffer InfiniteRunIR call s:InfiniteCommand('run-ir')
command! -buffer InfiniteInspect call s:InfiniteCommand('inspect')
let b:undo_ftplugin = "setlocal commentstring< shiftwidth< softtabstop< expandtab< autoindent< makeprg< errorformat< | delcommand -buffer InfiniteCheck | delcommand -buffer InfiniteRun | delcommand -buffer InfiniteRunOptimized | delcommand -buffer InfiniteRunIR | delcommand -buffer InfiniteInspect"
