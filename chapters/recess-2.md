# Recess: One Piece at a Time

## Develop a dependent expression from its required type

Write the final claim first, expose binders and compute the exact types of subexpressions before filling them. In a dependently typed language, filling a constructor argument can affect the expected type of a later piece. Work in small steps and treat a partially written fragment as a sketch, not a proof; validate its obligations as the context becomes concrete.

**Worked example.** To design a function that adds two sentinels to a length-n vector of atoms, first write an output family Vec Atom (succ (succ n)). The innermost value is the supplied vector; the first prepending produces Vec Atom (succ n), and the second establishes the target. You do not need induction merely because a numeral occurs in the type: the two constructors account for the indices directly.

**Exam check.** An unfinished branch should return Vec Atom (succ k), and the context offers a Vec Atom k. What is the next useful question? **Answer.** Ask whether the claim permits constructing one new Atom to prepend to the offered vector. Do not silence a length mismatch with an assumed conversion; adding a value and transporting across a proven equality are different operations.
