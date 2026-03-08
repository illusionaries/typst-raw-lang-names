# Typst Raw Lang Names

Generates a mapping of Typst `raw.lang` values to their corresponding language names. Should work identically to the internal implementation of Typst (I hope so...).

## Usage

Do a full generation:

```bash
cargo run > raw-lang-names.typ
```

Or just use the `raw-lang-names.typ` file in this repo.

I used it to do something like:

```typst
#import "raw-lang-names.typ": raw-lang-names

#show raw.where(block: true): it => {
  block(width: 100%, radius: 5pt, fill: luma(97%), inset: 10pt)[
    #it
    #if it.lang != none {
      let lang = syntax-names.at(it.lang, default: it.lang)
      place(end + top, align(start, text(fill: gray, size: 0.75em, lang)))
    }
  ]
}
```

![rendered result of the above show rule](assets/raw-show.png)
