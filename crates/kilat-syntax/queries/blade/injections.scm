; Query Kilat untuk tree-sitter-blade v0.12.3 (MIT, EmranMR/tree-sitter-blade).
; Dari queries/injections.scm grammar, tanpa pola `envoy` (#has-ancestor?
; tidak didukung binding Rust), ditambah injeksi HTML <script>/<style>
; (tree-sitter-html 0.23.2 queries/injections.scm).

((php_only) @injection.content
  (#set! injection.language "php_only"))

((parameter) @injection.content
  (#set! injection.include-children)
  (#set! injection.language "php_only"))

((script_element
  (raw_text) @injection.content)
  (#set! injection.language "javascript"))

((style_element
  (raw_text) @injection.content)
  (#set! injection.language "css"))

; Livewire: <div wire:click="baz++">
(attribute
  (attribute_name) @_attr
  (#any-of? @_attr "wire:model" "wire:click" "wire:stream" "wire:text" "wire:show")
  (quoted_attribute_value
    (attribute_value) @injection.content)
  (#set! injection.language "javascript"))

; AlpineJS: <div x-data="{ foo: 'bar' }"> dan <div :foo="bar" @click="baz()">
(attribute
  (attribute_name) @_attr
  (#match? @_attr "^(x-[a-z]+|[:@][a-z]+)")
  (#not-any-of? @_attr "x-teleport" "x-ref" "x-transition")
  (quoted_attribute_value
    (attribute_value) @injection.content)
  (#set! injection.language "javascript"))
