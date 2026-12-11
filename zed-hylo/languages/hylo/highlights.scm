; Adapted from natsukagami/tree-sitter-hylo, Apache-2.0.
; Revision 494cbdff0d13cbc67348316af2efa0286dbddf6f.
; Universal Rules
;; References default to variables; more specific rules below override this.
(selector_expr (selector (identifier_expr entity: (identifier) @variable)))

["(" ")" "[" "]" "{" "}"] @punctuation.bracket
["," ":" ";" "."] @punctuation.delimiter
"->" @operator

(name_type_expr qualifier: (selector identifier: (identifier_expr (identifier) @type)))

; Patterns
;; binding patterns
(binding_pattern pattern: (identifier) @variable)
(tuple_pattern "(" @punctuation ",")
(tuple_pattern "," ")" @punctuation)
(tuple_pattern_element ":" @operator)
(tuple_pattern_element label: (identifier) @variable pattern: (identifier))
(tuple_pattern_element pattern: (identifier) @variable !label)

; Import
"import" @keyword
(import_decl (identifier) @type)

; Namespace
"namespace" @keyword
(namespace_head name: (identifier) @type)

; Function Decl
"fun"  @keyword
;; Function names
(function_memberwise_init) @constructor
(function_name (identifier) @function)
(function_decl head: (function_head (function_name (identifier) @function)) !body)
(function_name "init" @constructor)
(function_name (identifier) @constructor (#eq? @constructor "deinit"))
(deinit_decl "deinit" @constructor)
;; Parameters
(parameter_decl label: (identifier) @label)
(parameter_decl label: (identifier) @variable.parameter !name)
(parameter_decl name:  (identifier) @variable.parameter)
(parameter_decl "=" @operator)
(parameter_passing_convention) @keyword
;; Typealiases
(type_aliases_clause_item lhs: (identifier) @type)
(type_aliases_clause_item "=" @operator)
;; Body
(method_introducer) @keyword

; Struct Decl
"type" @keyword
(product_type_head name: (identifier) @type)
(product_type_decl (binding_decl pattern: (binding_pattern pattern: (identifier) @property)))

; Trait Decl
"trait" @keyword
(trait_head name: (identifier) @attribute @preproc @trait)
(associated_type_decl name: (identifier) @type)
(associated_type_decl "=" @operator)

; Conformance
"conformance" @keyword

; Extension Decl
"extension" @keyword

; Associated Type
(associated_type_decl name: (identifier) @type)

; Subscript
"subscript" @keyword
(subscript_head name: (identifier) @function)
(subscript_impl (subscript_introducer) @keyword)

; Property
"property" @keyword
(property_head name: (identifier) @property)

; Type Alias
"typealias" @keyword
(type_alias_head name: (identifier) @type)
(type_alias_decl "=" @operator)

; Generics
;; Decls
(generic_clause "<" @punctuation.bracket ">" @punctuation.bracket)
(generic_type_parameter "@type" @attribute)
(generic_type_parameter name: (identifier) @type)
(generic_type_parameter "variadic" @attribute)
(generic_value_parameter "@value" @attribute)
(generic_value_parameter name: (identifier) @variable.parameter)
;; Uses
(static_argument_list "<" @punctuation.bracket ">" @punctuation.bracket)
(static_argument ["@type" "@value"] @attribute)

; Statements
;; Discard
(discard_stmt "=" @operator)
;; Loops
["do" "while" "for"] @keyword
(for_stmt "in" @keyword)
;; Jumps
"return"   @keyword
"yield"    @keyword
"break"    @keyword
"continue" @keyword
;; Conditional
"if"    @keyword
"else"  @keyword
"match" @keyword
;; Binding
(binding_decl pattern: (binding_pattern introducer: (binding_introducer) @keyword))
(binding_introducer) @keyword (#eq? @keyword "var")
(binding_introducer) @keyword (#eq? @keyword "inout")
(binding_decl "=" @operator)

; Expr
;; Operators
(infix_operator) @operator
(assignment_operator) @operator
(prefix_operator) @operator
(postfix_operator) @operator
(type_casting_expr operator: ["as" "as!" "as*"] @keyword)
;; Inout
(inout_expr "&" @keyword)
;; Compound Expr
(value_member_expr selector: (selector identifier: (identifier_expr (identifier) @property)))
(value_index_expr index: (value_member_index) @property)
;;; Function / Method calls
(function_call_expr head: (selector_expr (selector identifier: (identifier_expr (identifier) @function))))
(function_call_expr head: (_ (selector identifier: (identifier_expr (identifier) @function)) .))
(call_argument label: (identifier) @label)
(call_argument ":" @operator)
(subscript_call_expr head: (selector_expr (selector identifier: (identifier_expr (identifier) @function))))
(subscript_call_expr head: (_ (selector identifier: (identifier_expr (identifier) @function)) .))
(subscript_call_expr "[" @punctuation)
(subscript_call_expr "]" @punctuation)
;; Primary Expr
(implicit_member_ref "." @punctuation.special)
;; Tuples
(tuple_expr "(" @punctuation ",")
(tuple_expr "," ")" @punctuation)
(tuple_expr_element label: (identifier) @label)
(tuple_expr_element ":" @operator)
;; Compound Literals
(buffer_literal "[" @punctuation.bracket "]" @punctuation.bracket)
(map_literal "[" @punctuation.bracket ":" @punctuation.delimiter "]" @punctuation.bracket)
(map_component ":" @operator)
;; Literals
(selector_expr (selector (identifier_expr (identifier) @variable.special (#eq? @variable.special "self"))))
(selector_expr (selector (identifier_expr (identifier) @variable.special (#eq? @variable.special "yielded"))))
(integer_literal) @number
(floating_point_literal) @number
(boolean_literal) @boolean
(unicode_scalar_literal) @string.special
(simple_string)     @string
(multiline_string)  @string
;; Special Entities
(function_entity_identifier name: (identifier) @function)
(function_entity_identifier label: (identifier) @label)
(function_entity_identifier ":" @operator)

; Types
;; Arrays
(array_type_expr "[" @punctuation.bracket "]" @punctuation.bracket)
;; Floats
(existential_type_expr "any" @keyword)
"some" @keyword
;;; Type paths
(name_type_expr selector: (selector identifier: (identifier_expr (identifier) @type)))
;; Conformance Lenses
(conformance_lens_type_expr trait: (identifier) @attribute @preproc @trait)
;; Tuple Types
(tuple_type_expr "{" @punctuation.bracket)
(tuple_type_expr "}" @punctuation.bracket)
(tuple_type_element label: (identifier) @label)
(tuple_type_element ":" @operator)
;; Builtin Types
(name_type_expr qualifier: (selector identifier: (identifier_expr (identifier) @type.builtin (#eq? @type.builtin "Builtin"))))
(name_type_expr qualifier: (selector identifier: (identifier_expr (identifier) @type.builtin (#eq? @type.builtin "Self"))))
(name_type_expr qualifier: (selector identifier: (identifier_expr (identifier) @type.builtin (#any-of? @type.builtin "Void" "String" "Float32" "Float64" "Bool" "Any" "Never" "Union"))))
(name_type_expr qualifier: (selector identifier: (identifier_expr (identifier) @type.builtin (#any-of? @type.builtin "Int" "Int8" "Int16" "Int32" "Int64"))))

; Operator Decls
"operator" @keyword
(operator_notation) @attribute
(operator) @operator
(precedence_group)? @attribute

;; Where Clauses
"where" @keyword
(value_constraint_expr "@value" @attribute)
(equality_constraint "==" @operator)
(trait_composition "&"* @operator)
(trait_composition
  (name_type_expr (selector identifier: (identifier_expr (identifier) @attribute @preproc @trait))))
(conformance_list
  (name_type_expr (selector identifier: (identifier_expr (identifier) @attribute @preproc @trait))))

; Modifier
(access_modifier) @attribute
(receiver_modifier) @keyword
(receiver_effect) @keyword
(static_modifier) @attribute
(decl_attr (attribute_name) @attribute)

; Misc
(single_line_comment) @comment
((single_line_comment) @comment.doc (#match? @comment.doc "^///(\\s*$|\\s+.*)"))
(block_comment)       @comment
(pragma_expr)         @keyword

; Hylo 0.0.9 syntax recovered as identifiers by the pinned grammar.
; Limit these patterns to error recovery so ordinary identifiers keep their
; normal captures. The grammar still uses "type" and "conformance".
(ERROR "public" @attribute)

; The older subscript signature expects ":" where modern Hylo uses "->".
; Recovery can leave the result type directly under ERROR or inside a parameter.
; A wildcard allows the recovered ERROR child, which parameter_decl cannot
; contain in a valid parse.
(ERROR
  (subscript_head)
  . (ERROR ")" (prefix_operator) @_arrow)
  . (identifier) @type
  . (ERROR "<" @punctuation.bracket . (identifier) @type . ">" @punctuation.bracket "{")
  (#eq? @_arrow "->"))

(ERROR
  (subscript_head)
  . (ERROR ")" (prefix_operator) @_arrow)
  . (_
    label: (identifier) @type
    (ERROR "<" @punctuation.bracket . (identifier) @type . ">" @punctuation.bracket "{"))
  (#eq? @_arrow "->"))

(ERROR
  (identifier) @keyword
  (#any-of? @keyword "let" "set" "while" "yield"))

(ERROR
  (identifier) @_introducer
  . (identifier) @variable
  (#any-of? @_introducer "let" "yield"))

(ERROR
  "if" . (identifier) @variable.special "." . (identifier) @function "("
  (#eq? @variable.special "self"))

(ERROR
  (identifier) @keyword
  . (identifier) @type
  (#any-of? @keyword "struct" "given"))

(ERROR
  (identifier) @_declaration
  . (identifier)
  . (identifier) @keyword
  . (identifier) @attribute @preproc @trait
  ("&" @operator . (identifier) @attribute @preproc @trait)*
  (#any-of? @_declaration "struct" "given")
  (#eq? @keyword "is"))

(ERROR
  . (identifier) @keyword .
  (#eq? @keyword "auto"))

; An annotation can be recovered separately after a closing brace.
(ERROR
  (ERROR) @_at
  . (identifier) @attribute
  . (simple_string)
  (#eq? @_at "@")
  (#eq? @attribute "extern_c_indirect"))
