; Sumber: tree-sitter-md 0.5.4 tree-sitter-markdown-inline/queries/injections.scm (lisensi MIT). Disalin apa adanya kecuali disebut lain.
((html_tag) @injection.content
  (#set! injection.language "html"))

((latex_block) @injection.content
  (#set! injection.language "latex"))
