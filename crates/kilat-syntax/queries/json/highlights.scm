; Sumber: tree-sitter-json 0.24.8 queries/highlights.scm (lisensi MIT). Disalin apa adanya kecuali disebut lain.
(pair
  key: (_) @string.special.key)

(string) @string

(number) @number

[
  (null)
  (true)
  (false)
] @constant.builtin

(escape_sequence) @escape

(comment) @comment
