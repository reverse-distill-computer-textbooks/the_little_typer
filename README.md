# The Little Typer: study guide

Independent companion to Daniel P. Friedman and David Thrane Christiansen, *The Little Typer* (MIT Press, 2018, ISBN 9780262536431). The order follows the [publisher’s contents](https://mitpress.ublish.com/book/the-little-typer): 16 numbered chapters, two interleaved recesses, and two appendices. Within a chapter, section labels are editorial study aids, not section titles from the book. The book's dialogue, diagrams, and exercises are not reproduced.

## Read it

Run `python3 -m http.server 8000 --bind 127.0.0.1` from the repository root and open [localhost:8000](http://127.0.0.1:8000/). The reader has full-text search, chapter and section navigation, and inline source previews. Its Markdown, sanitization, and syntax-highlighting libraries are loaded from version-pinned CDNs. Alternatively, open [the Markdown introduction](start.md) and follow [the chapter manifest](chapters.json) directly. This repository does not assume a public Pages deployment.

## Run the tagged-frame lab

The [official author site](https://thelittletyper.com/) recommends installing the Pie package for Racket. The original examples below use Racket CS 8.18 and [Pie](https://github.com/the-little-typer/pie/tree/2c89553a693ac6688b16d722f416914f2e9aa4c3) at commit `2c89553a693ac6688b16d722f416914f2e9aa4c3`.

```sh
raco pkg install --auto pie
racket examples/tagged-frame.rkt
python3 -m unittest discover -s tests -v
python3 examples/tagged_frame.py
rustc --edition=2021 --test examples/tagged_frame.rs -o /tmp/pie-frame-tests
/tmp/pie-frame-tests
rustc --edition=2021 examples/tagged_frame.rs -o /tmp/pie-frame
/tmp/pie-frame
```

Pie checks two concrete normal forms and a length-polymorphic payload preservation proof. Both runtime models print `7 4 9` and test 1,533 retaggings of binary payloads plus fixed boundary cases. Rust uses bounded `u32`; Python uses arbitrarily large integers but its annotations do not enforce natural numbers. These are behavioral models, not implementations of Pie's type system.

Original notes and examples are covered by [the repository license](LICENSE); the book and Pie have their own terms.
