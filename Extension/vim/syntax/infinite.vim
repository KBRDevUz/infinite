" INFINITE language syntax (MIT).
if exists("b:current_syntax") | finish | endif
syn keyword infiniteKeyword fn let mut move return if else while class record try catch throw print
syn keyword infiniteType int float bool string floats bigint decimal matrix rational complex array unit
syn keyword infiniteBoolean true false
syn match infiniteNumber "\<\d\+\(\.\d\+\)\?\([eE][+-]\?\d\+\)\?\>"
syn match infiniteComment "//.*$"
syn region infiniteString start=+"+ skip=+\\.+ end=+"+ oneline
syn match infiniteOperator "->\|::\|==\|!=\|<=\|>=\|[+*/%<>=!-]"
hi def link infiniteKeyword Keyword
hi def link infiniteType Type
hi def link infiniteBoolean Boolean
hi def link infiniteNumber Number
hi def link infiniteComment Comment
hi def link infiniteString String
hi def link infiniteOperator Operator
let b:current_syntax = "infinite"
