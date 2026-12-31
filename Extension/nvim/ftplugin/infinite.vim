setlocal commentstring=//\ %s
setlocal shiftwidth=4 softtabstop=4 expandtab
setlocal makeprg=inf\ check\ %
let b:undo_ftplugin = "setlocal commentstring< shiftwidth< softtabstop< expandtab< makeprg<"
