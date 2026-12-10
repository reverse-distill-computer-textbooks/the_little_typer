# Appendix A: The Way Forward

## Carry the model into a larger language, not the exact notation

The point of a tiny teaching language is to expose constructors, eliminators, motives, and transfers via equality. Larger dependently typed systems add libraries and tools for routine proofs, often hiding some of those terms behind automation. In porting an example, decide whether the new system uses the same notion of propositions, what counts as definitional equality, and where proofs can be turned into data. A matching type name does not establish an identical implementation or logical interface.

## Work a small translation by hand

Suppose a routing table advertises that it holds exactly four ports. In a length-indexed API, a client supplies an index constructed for that capacity. The same idea in another system might use a subtype pairing a natural with a proof that it is below four. Write down how to translate the values in both directions, then show each direction respects the meaning of the index. This is more reliable than replacing a constructor name with a similar-sounding name imported from a library.

## Exam check

**Q.** Why preserve a small handwritten example even if a proof tactic can solve it automatically? **A.** It gives a reference for the intended obligations and helps you detect when a tactic has proved an easier but different statement.
