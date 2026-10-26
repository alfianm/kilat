; Query Kilat untuk tree-sitter-vue-next 0.1.0. Query bawaan grammar memakai
; predikat khusus Neovim (#lua-match?, #gsub!), jadi ditulis ulang di sini.
; Bagian HTML mengikuti tree-sitter-html 0.23.2 queries/highlights.scm (MIT).

; Vue
(directive_name) @keyword
(directive_modifier) @function.method
(dynamic_directive_inner_value) @variable
("@" . (directive_value) @function)
(":" . (directive_value) @attribute)
("#" . (directive_value) @variable)
("." . (directive_value) @property)
["{{" "}}"] @punctuation.special
["[" "]"] @punctuation.bracket

; HTML
(tag_name) @tag
(erroneous_end_tag_name) @tag.error
(doctype) @constant
(attribute_name) @attribute
(attribute_value) @string
(comment) @comment
["<" ">" "</" "/>"] @punctuation.bracket
