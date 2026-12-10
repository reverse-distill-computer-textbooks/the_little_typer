# Start here

*The Little Typer* (MIT Press, 2018) starts with ordinary expressions and asks how much more a type can say than “this returns a number.” The later chapters make the answer concrete: a result type can mention its inputs, assert an equality, or contain evidence that a candidate cannot work.

## How to study

First write the **type** you want. Ask what data a constructor requires. When eliminating a value, write down whether the result type stays fixed or depends on the value you inspected. Before writing an induction step, name the **motive** (the family of goals) and specialize it to both the smaller input and its successor.

1. **Chapters 1–5:** compare terms at a type, build naturals and lists, and choose fixed-result eliminators.
2. **Chapters 6–11:** use vector indices to state shape, motives to express changing goals, and equality to move between related types.
3. **Chapters 12–16:** return witnesses and alternatives, make invalid inputs unrepresentable, and turn “yes” or “no” into evidence you can use.

The numbering and recess placement follow the [MIT Press contents](https://mitpress.ublish.com/book/the-little-typer). In-chapter headings and worked examples are independent. For the language and errata, see [the authors’ site](https://thelittletyper.com/).

## Lab: retag without touching the payload

Imagine a record made of a numeric marker followed by a fixed number of slots. If its payload has length `n`, attaching the marker creates a vector of length `add1 n`. Replacing the marker must preserve that index *and* preserve every payload value. A shape guarantee is not, by itself, a content guarantee.

![A successor-length vector has one marker slot and an n-slot payload. Retag replaces only the marker.](assets/tagged-frame.svg)

- [Pie: dependent signature and equality evidence](examples/tagged-frame.rkt)
- [Python: tuple model](examples/tagged_frame.py)
- [Rust: slice model](examples/tagged_frame.rs)

The same-length retag operation consumes a `Vec Nat (add1 n)`. Pie's `tail` uses that successor index; no empty case is possible. The proof uses `same` after the checker normalizes the tail of the new constructor. In Python and Rust the bounds arrive at runtime: supplying an empty slice or tuple yields no result. Neither model’s type promises that its output retains the same length.

Try describing “replace payload slot zero” before writing code. You will need a *nonempty payload*, not just a nonempty frame. Its input has length `add1 (add1 n)`: one for the marker, one for the first payload slot, and `n` remaining slots. See [the exact-length chapter](chapters/06.md) for the distinction between storing a length and enforcing it.
