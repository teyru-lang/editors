# Teyru for VS Code

Syntax highlighting, brackets and snippets for the [Teyru](https://github.com/teyru-lang/Teyru)
language — the Java-like language whose compiler lives in that repository.

Teyru source files use the `.teyru` extension.

## What this extension does

- **Syntax highlighting** for the whole language as *this* compiler accepts it,
  not as Java accepts it:
  - canonical style omits semicolons: the grammar scopes `;` as
    `invalid.illegal.semicolon`, flagging it as non-canonical style — but
    the language accepts it, treating a semicolon like a newline terminator
    and ignoring it (`TY-SYN-0001` is no longer produced)
  - the colon forms: `for (init : cond : update)`, `for ( : : )`, `for (x : xs)`,
    and the lone `:` that separates enum constants from enum members
  - native properties, including the `get` / `set` accessors and the `field` /
    `value` names that are only meaningful inside them
  - `val` / `var`, `native` members, `package teyru`
  - annotation types: `@interface Name { ... }` reads as a declaration, with
    `interface` highlighted as the keyword it is, not as the annotation name
  - the Java 25 surface: `record`, `sealed` / `permits` / `non-sealed`, `yield`,
    `when` guards, `_` unnamed variables, text blocks, pattern matching
  - comments, text blocks, string and character escapes, and every numeric
    literal form the lexer has (`0x`, `0b`, leading-`0` octal, `_` separators,
    `L` / `f` / `F` / `d` / `D` suffixes, exponents, a leading point like `.5`,
    and a suffix with no point at all like `1f` and `2d`)
- **Bracket matching, auto-closing, comments and folding** —
  `language-configuration.json`.
- **Snippets** for classes, interfaces, records, sealed interfaces, enums (both
  forms), `main`, all four `for` shapes, switch expressions with `yield`,
  pattern switches with `when`, `try` / `catch` / `finally`, `try` with
  resources, properties, native methods, `package` and `import`.

## What this extension does not do

- **No language-server client.** The compiler ships `teyru lsp` (diagnostics and
  same-file go-to-definition) as a separate stdin/stdout server; this extension
  does not run it or speak LSP, so there is no completion, go-to-definition,
  rename, hover, formatting or refactoring from inside VS Code through this
  extension.
- **No in-editor diagnostics from this extension.** Errors such as `TY-SYN-0006`
  are shown by the compiler (or by an editor client wired to `teyru lsp`), not
  by this TextMate/snippets extension.
- **No semantic highlighting.** Everything above is the TextMate grammar, so it
  is lexical only: the editor cannot tell a type name from a variable name, and
  a word that is only contextually a keyword (`record`, `when`, `field`, …) is
  highlighted by shape.

The patterns are also written to the intersection of what the engines accept.
Oniguruma and JavaScript (above) are two; the third is PCRE, which is the engine
Linguist compiles a grammar with to highlight a language on GitHub. PCRE cannot
look behind an unbounded number of characters, so the `import`, `package`,
`module` and generic-closing rules consume the word in front of them instead of
asserting on it, and the rule for a closing `>` is tried before the rules for
the name it closes. Anything added here has to keep compiling under all three.

Being lexical, there are places where the grammar cannot be right, and they are
listed here so that a reader meets them as a known limit rather than as a bug:

- **A statement label is not told apart from anything else that ends in a
  colon.** `outer:` before a loop and the `LOWER_CASE_WITH_DASHES:` that ends the
  constants of an enum have the same shape, and the grammar has no scope to
  choose between them: in both, the colon comes out as
  `keyword.operator.ternary.teyru`. The name itself is still highlighted, as
  `constant.other` or as `variable.other` by its case.
- **A closing angle bracket is only guessed at.** `<` and `>` are scoped as
  generic delimiters when a type name or a `>` stands before them, which is
  what the language's own lexer has to do as well (it returns `>>` as two
  tokens). The consequence is that the end of `Map<String, List<Integer>>`
  reads as one `keyword.operator.bitwise.teyru` and not as two closers.
- **`field` and `value` are coloured as builtins wherever they stand alone**,
  not only inside the accessor block they belong to: a local named `value` in
  an ordinary method is coloured the same as the `value` of a setter.
- **`default` inside an `@interface` body is a `keyword.control`**, the same
  scope a `switch` label uses. The tree-sitter grammar can tell the two apart
  because it knows which body it is in; a TextMate grammar would need a region
  around every annotation type to do the same.
- **An annotation's arguments are not a region of their own.** The name in
  `@Value("${server.port}")` and the named pairs of `@RequestParam(name = "x")`
  are highlighted like any other expression, so the `=` is an assignment and
  the argument name is a `variable.other` rather than a parameter.
- **A literal that is never closed runs to the end of the file.** An
  unterminated `"`, `'`, `/*` or `"""` colours everything after it as that
  literal, because TextMate has no error recovery. The compiler reports the
  same file with `TY-SYN-0006`, and that diagnostic is the authority.
- **A text block is one flat string.** Nothing inside it is highlighted further:
  HTML, JSON or SQL written in a text block is `string.quoted.triple.teyru` from
  the first line to the last.

## Build the `.vsix`

From this directory:

```sh
npx --yes @vscode/vsce package
```

That writes `teyru-0.1.0.vsix` here. To keep the repository clean, write it
somewhere else instead:

```sh
npx --yes @vscode/vsce package --out /tmp/teyru-0.1.0.vsix
```

## Install

```sh
code --install-extension teyru-0.1.0.vsix
```

Then open any `.teyru` file. If a file is already open, run
**Developer: Reload Window**.

## Check the grammar

`tools/check-grammar.mjs` reads the compiler in this repository and verifies
that the grammar has not drifted from it. It needs a checkout of the repository
and nothing else — plain Node, no dependencies:

```sh
node tools/check-grammar.mjs
```

It checks three things and exits non-zero if the first two fail:

1. **Keywords.** Every keyword in the `var keywords` table in
   `internal/lexer/lexer.go` appears in a `keyword-lexer-*` pattern, and no
   `keyword-lexer-*` pattern contains a word the lexer does not have. Words in
   `keyword-contextual-*` patterns are listed separately, and any of them that
   is *also* a lexer keyword is an error — contextual words like `record` and
   `when` are plain identifiers to the lexer.
2. **Patterns.** Every `match`, `begin` and `end` compiles as a `RegExp`, every
   `include` resolves to a repository entry, and every pattern that matches
   something names a scope. The regexes are also checked for Oniguruma-only
   syntax that JavaScript cannot compile, so they stay portable.
3. **Coverage.** The comment, string, character and number rules are run over
   every `tests/programs/*.teyru` and `lib/*.teyru`, and the number of lines
   touched is printed per file. The percentage is reported, never a failure: it
   counts the lines carrying a literal or a comment, and a Teyru line made of
   identifiers and operators is not supposed to be counted. What *is* a failure
   is a comment, string or character rule still open at end of file — that
   would swallow the rest of the file in an editor too.

That check is a scanner written for this grammar. A stronger one is to run the
grammar through the tokeniser the editor actually uses — `vscode-textmate` with
`vscode-oniguruma`, the pair VS Code loads — over every `.teyru` file in the
compiler repository and its suite, and to fail on any file whose rule stack is
still deeper than the grammar root at end of file. That is how the brace-less
`for (...) statement` form was caught: its header stayed open and coloured the
rest of the file as `meta.control.for`. A second such run compares the grammar's
`constant.numeric` spans against the tokens `internal/lexer/lexer.go` emits, for
the literal forms the grammar can get wrong on its own (`.5`, `1f`, `2d`). Both
need npm, so neither is part of this repository.

## Status and licence

Not published on the Marketplace. The grammar is written by hand for this
extension; it is not derived from VS Code's bundled Java grammar or from any
other third-party grammar.

Licensed under GPL-2.0-only, the same terms as the compiler.
