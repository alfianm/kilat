; Sumber: tree-sitter-html 0.23.2 queries/injections.scm (lisensi MIT). Disalin apa adanya kecuali disebut lain.
((script_element
  (raw_text) @injection.content)
 (#set! injection.language "javascript"))

((style_element
  (raw_text) @injection.content)
 (#set! injection.language "css"))
