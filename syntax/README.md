# Air Syntax

## 1. Goals and Principles

- Generality and flexibility: syntax and semantics are decoupled; semantics are expressed through schemas.
- Sound rules: lean, consistent, and intuitive.
- Parsing complexity: linear, unambiguous, and backtracking-free.
- Readability: combine syntactic sugar and syntactic salt, sharpen distinctions, highlight what matters, reduce noise, and eliminate confusion.

## 2. Basics

### 2.1 Lexicon

- **Whitespace**: space, tab, LF, and CRLF. A lone CR is invalid everywhere.
- **Graphic characters**: ASCII `0x20`–`0x7E`.
- **Delimiters**: space ` `, `,`, `;`, `:`, `(`, `)`, `[`, `]`, `{`, `}`, `<`, `>`, and `'`.
- **Word**: the longest sequence of non-delimiter graphic characters.

### 2.2 Syntax Forms

- **Word form**: a form consisting of a single word.
- **Delimited form**: a form enclosed by a pair of delimiters:
  - Text form: `'...'`.
  - Tuple form: `(...)`.
  - List form: `[...]`.
  - Map form: `{...}`.
  - Group form: `<...>`.
- **Prefix-delimited form**: a word form immediately followed by a delimited form. The prefix is called a `schema`.
- **Bounded form**: a word form, a delimited form, or a prefix-delimited form.
- **Unbounded form**: every form other than a bounded form.

### 2.3 Syntactic Sugar for Prefix-Delimited Forms

- `schema<'...'>` can be written as `schema'...'`.
- `schema<(...)>` can be written as `schema(...)`.
- `schema<[...]>` can be written as `schema[...]`.
- `schema<{...}>` can be written as `schema{...}`.

## 3. Values

### 3.1 Text

Text is an arbitrary Unicode string.

Text syntax starts with a single-quoted literal segment `'xxx'`. A literal segment cannot contain `'` or a raw line break.

Literal segments are joined by inter-segment escapes:

- `#xxx`: Unicode code point `xxx` in lowercase hexadecimal digits.
- `_`: no effect.
- `|`: LF.
- `/`: CRLF.
- `^`: a single quote `'`.
- `!comment`: ignores the rest of the line.

After an escape sequence, an optional LF or CRLF followed by any number of spaces or tabs may precede the next literal segment.

Examples:

```text
'🜁: Alchemical Symbol For Air'
➔ 🜁: Alchemical Symbol For Air

'"a"'^'a'^#1f701#27#22#20#9#d#a''
➔ "a"'a'🜁'" \t\r\n

    '()[]{}<>\|/'^_
    '"`^*+=-~_.,:;!?@#$%&'_!this is a comment
    ''#1f701#27#22#20#9#d#a''
➔ ()[]{}<>\|/'"`^*+=-~_.,:;!?@#$%&🜁'" \t\r\n
```

A **lean text** is a text whose characters are all printable ASCII (`0x20`–`0x7E`). A **plain text** is a nonempty lean text containing no delimiter.

A plain text can be written literally as a word. A lean text can be written explicitly as `_'...'`; the quoted part uses the text syntax and must be printable ASCII.

```text
a
a_string
str2
%
+
+=
+u
?a
a?
!
?

a-b
➔ a-b

a.b.c
➔ a.b.c

_'[0, 1, 2]'
➔ [0, 1, 2]

_'"a"'^'a'^#3f#27#22#29#20#28''
➔ "a"'a'?'") (

_'abcdefghijklmnopqrstuvwxyz'_
'()[]{}<>\|/'^_
'"`^*+=-~_.,:;!?@#$%&'_!this is a comment
' 0123456789'_
'ABCDEFGHIJKLMNOPQRSTUVWXYZ'
➔ abcdefghijklmnopqrstuvwxyz()[]{}<>\|/'"`^*+=-~_.,:;!?@#$%& 0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ
```

### 3.2 Bit

A bit is a bit string of arbitrary length. A zero-bit bit string is also called a **unit**.

The bit schema is `bit`; its parameter is text. Binary is the default; `B` selects explicit binary; `X` selects hexadecimal (four bits per digit); hexadecimal digits use lowercase `a`–`f`.

Syntactic sugar:

- `.` is sugar for `bit''`.
- `true` is sugar for `bit'1'`.
- `false` is sugar for `bit'0'`.

Examples:

```text
.
true
false
bit'01'
bit'B101'
bit'X1'
bit'X01'
bit<'Xabcdef'>
```

### 3.3 Integer and Decimal

Int is an arbitrary-precision integer; Decimal is an arbitrary-precision decimal.

The integer schema is `integer`; its parameter is text. It consists of a sign (`+`, `-`, or none), a radix (binary `B`, decimal `D`, or hexadecimal `X`), and a digit sequence (`0-9a-f`). `+` may be omitted; radix `D` may be omitted; zero must be unsigned; the digit sequence cannot be empty.

The decimal schema is `decimal`; its parameter is text. It has two syntactic forms:

- Fixed-point form: sign (`+`, `-`, or none), integer part (digit sequence), decimal point (`.`), and fractional part (digit sequence). `+` may be omitted; zero must be unsigned.
- Floating-point form: sign (`+`, `-`, or none), exponent (`E` sign digit sequence), multiplication sign (`*`), and significand (digits `.` digit sequence). `+` may be omitted; zero must be unsigned; exponent zero must be unsigned; the first digit of a nonzero decimal significand must not be zero.

Syntactic sugar:

- `integer'...'` and `decimal'...'` can be shortened to `0...`.
- A positive decimal integer `integer'+D...'` can be shortened to `...`.
- A positive decimal `decimal'+D...'` can be shortened to `...`.

Examples:

```text
123
0-123
0X7f
0-B1110
0-D123
integer'-123'

12.3
0-12.3
0-E-12*3.456
decimal'-12.3'
```

### 3.4 List and Tuple

A list or tuple is an arbitrary-length sequence of arbitrary values.

A list is written as `[...]`; a tuple is written as `(...)`. Elements are separated by `,`; a trailing comma is optional.

Each element is a value, written as an unbounded form.

Examples:

```text
[]
()
[a, b]
(a, b)
(a)
(a,)
[a b c]
(a b c)
```

### 3.5 Map and KeyValue

A map is an ordered map of arbitrary length. Keys are arbitrary Unicode strings, values are arbitrary values, and duplicate keys are not allowed.

A map is written as `{...}`. Entries are separated by `,`; a trailing comma is optional.

An entry is `key: value`; the key is written as a plain text literal or a text form, and the value is an unbounded form.

A key-value pair is written as `key: value`; the key is written as a plain text literal or a text form, and the value is an unbounded form.

Syntactic sugar:

- When a map value is a unit, only the key may be written.

Examples:

```text
{}
{a: 1, b: 2}
{a: 1, b: 2,}
{a, b: c}
{'a': 1}

a b c: d
a: c d e
a: b: c
a b c; d e: f
a: b; c d
```

### 3.6 Tree

A tree is a binary tree; a node's left and right subtrees cannot both be empty.

A tree value is written as a sequence of an odd number of forms `a1 a2 ... an` separated by whitespace; comments are allowed. In `a b c`, `a` is the left subtree, `b` is the root, and `c` is the right subtree. If `a` or `c` is `_`, that subtree is empty.

The sequence is parsed into a tree by right association. Semicolons adjust the association order: `a1 a2 ... ai; aj ... an` associates like `<a1 a2 ... ai> aj ... an`. A trailing semicolon is optional.

A plain text can be written literally in an unbounded form if its first character is not a digit and it is not `.`, `true`, `false`, or `_`.

Examples:

```text
a b c
_ a b
a b _
a b c d e
<a> d e
_ <a b c> d

a b c; d e          = <a b c> d e
a; b c              = a b c
a b c;              = a b c
a b c; d e;         = a b c; d e

a; b c; d e; f g    = <<a b c> d e> f g
a b c; d e; f g     = <<a b c> d e> f g

[a, b c d; e f, g h i] = [a, <b c d> e f, g h i]
[a, b c d, e f g]      = [a, b c d, e f g]
```

## 4. Comments

The comment schema is `!`; its parameter is any value. Comments produce no value.

Examples:

```text
!<a>
!(a, b)
![a, b]
!{a}
!'comment'
```

## 5. Required Separation

A comment must not be immediately adjacent to a value.

A comma, colon, semicolon, or right delimiter may be immediately preceded by a value or a comment, but must not be immediately followed by a value or a comment.

**Invalid** examples:

```text
!'a'(1)
[1]!'a'
[a,b]
[a,!'b']
{a:b}
a:b
{a:!'b' c}
a;b c
a;!'b' c d
<a>b c
<a>!'b' c d
```

## 6. Compact Container Sugar

A compact container denotes the same arbitrary-length sequence or map value as its comma-separated expanded form.

A `(`, `[`, or `{` immediately followed by `,` starts a compact container. Its elements or entries are separated by whitespace, and comments are allowed under the required-separation rules:

- `(, ...)`: tuple; each element is a value, written as a bounded form.
- `[, ...]`: list; each element is a value, written as a bounded form.
- `{, ...}`: map; each entry is `key value`; the key is a text form and the value is a bounded form.

A map key in a compact map can be written literally if it is a plain text.

A value position is a tuple/list element position or a map value position. A plain text in a value position can be written literally if its first character is not a digit and it is not `.`, `true`, or `false`.

Examples:

```text
(, 1 2 3)       = (1, 2, 3)
[, a b c]       = [a, b, c]
{, a 1 b 2}     = {a: 1, b: 2}
schema(, a b c) = schema(a, b, c)
```

## 7. Container Tail-Element Sugar

The last element of a list or tuple, or the value of the empty-string key of a map, if it is a delimited form or a prefix-delimited form, may be moved after the container and placed immediately after it. Cascading is allowed; cascading associates to the right.

Examples:

```text
[a][b]              = [a, [b]]
(a)(b)              = (a, (b))
{a}[b]              = {a, '': [b]}
[a][b][c]           = [a, [b, [c]]]

[a]'b'              = [a, 'b']
[a]g(c)             = [a, g(c)]
{a}g(c)             = {a, '': g(c)}
[a]<b c d>          = [a, b c d]
[a]g(c)[d]          = [a, g(c, [d])]

f(a)[b]             = f(a, [b])
f(a)[b][c]          = f(a, [b, [c]])
f(a)<b c d>         = f(a, b c d)
f(a)'b'             = f(a, 'b')
f(a)g(c)            = f(a, g(c))
f(a)g(c)[d]         = f(a, g(c, [d]))
f(a)[b]g(c)         = f(a, [b, g(c)])
f(a)[b]g(c)[d]      = f(a, [b, g(c, [d])])
f(a)[b]'c'          = f(a, [b, 'c'])
f(a)g(c)h(d)        = f(a, g(c, h(d)))
f(a)bit'01'         = f(a, bit'01')
```
