; Query Kilat untuk tree-sitter-blade v0.12.3 (MIT, EmranMR/tree-sitter-blade).
; Diturunkan dari queries/highlights.scm grammar ("inherits: html"), dengan
; bagian HTML dari tree-sitter-html 0.23.2 queries/highlights.scm (MIT).

; Blade
[
  (directive)
  (directive_start)
  (directive_end)
  (conditional_keyword)
  (keyword)
  (php_tag)
  (php_end_tag)
] @keyword

[
  "{{"
  "}}"
  "{!!"
  "!!}"
] @punctuation.special

[
  "("
  ")"
] @punctuation.bracket

; HTML
(tag_name) @tag
(erroneous_end_tag_name) @tag.error
(doctype) @constant
(attribute_name) @attribute
(attribute_value) @string
(comment) @comment
["<" ">" "</" "/>"] @punctuation.bracket
