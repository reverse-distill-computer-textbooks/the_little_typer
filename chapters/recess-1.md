# Recess: A Forkful of Pie

[MIT Press edition contents](https://mitpress.ublish.com/book/the-little-typer). The topic headings are editorial.

## Try a small module before a complicated definition

The author’s [Pie implementation](https://github.com/the-little-typer/pie) supplies the language used by the book. Distinguish the host environment that runs Pie from the syntax accepted by a Pie module. Begin with a closed expression whose type you can predict. Exploring an atom, then a pair, then a projection gives three controlled checks; picking a hard recursive example first hides setup errors behind type errors.

## Separate a declaration, a body, and an observation

A claim announces the type intended for a named definition, while the definition supplies a body to check against it. For an example constant of type Atom, a quoted symbolic tag is plausible evidence, whereas a natural numeral is not. A typed equality check asks whether two expressions agree at the stated type. A failed check can come from mistyping the inputs before equality is even considered. Test the shape and type of each expression separately.

## Exam check

**Question.** If you claim a name has type Atom and then define it with a natural numeral, should Pie coerce the numeral into a quoted tag because the claim says Atom?

**Answer.** No. The claim is a checking obligation, not a conversion request. Either supply an atom or change the declaration to match the desired natural.
