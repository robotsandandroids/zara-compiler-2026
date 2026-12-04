if exists("b:current_syntax")
  finish
endif

syn keyword zaraKeyword if else for while return
syn keyword zaraOperatorKeyword new dynamic_cast
syn keyword zaraDeclaration fn class archetype impl extends alias
syn keyword zaraType void int float string
syn keyword zaraSelf self

syn match zaraFunction "\<fn\s\+\h\w*\s*\*\?\s\+\zs\h\w*"
syn match zaraType "\<[A-Z]\w*\>"

syn match zaraNumber "\<\d\+\.\d\+\>"
syn match zaraNumber "\<\d\+\>"

syn region zaraString start=+"+ skip=+\\.+ end=+"+

syn match zaraComment "//.*$"
syn region zaraComment start="/\*" end="\*/"

syn match zaraOperator "==\|!=\|<=\|>=\|[+\-*/<>=!&]"
syn match zaraDelimiter "[(){}\[\],.;]"

hi def link zaraKeyword Keyword
hi def link zaraOperatorKeyword Keyword
hi def link zaraDeclaration Statement
hi def link zaraType Type
hi def link zaraSelf Identifier
hi def link zaraFunction Function
hi def link zaraNumber Number
hi def link zaraString String
hi def link zaraComment Comment
hi def link zaraOperator Operator
hi def link zaraDelimiter Delimiter

let b:current_syntax = "zara"
