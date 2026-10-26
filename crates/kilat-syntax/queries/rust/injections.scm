; Sumber: tree-sitter-rust 0.24.2 queries/injections.scm (lisensi MIT). Disalin apa adanya kecuali disebut lain.
((macro_invocation
  (token_tree) @injection.content)
 (#set! injection.language "rust")
 (#set! injection.include-children))

((macro_rule
  (token_tree) @injection.content)
 (#set! injection.language "rust")
 (#set! injection.include-children))
