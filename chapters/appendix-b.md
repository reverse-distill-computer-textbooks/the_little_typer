# Appendix B: Rules are Made to be Spoken

## Read the rules as judgments with premises and a conclusion

Core language rules say when a term is meaningful, how its type is established, and when terms are definitionally equal. The context supplies the names and their declared types. A bidirectional checker sometimes synthesizes a type from the form of an expression and sometimes checks against an expected type. Follow the appropriate direction; assuming the expected answer and claiming to have synthesized it makes the implementation circular.

## Trace one check by supplying information in the right place

**Worked example.** Given a lambda that returns its input, start with an expected function type from natural numbers to natural numbers. Extend the context with a natural argument, look up that argument in the body, and check its type against the expected natural result. If only the unannotated lambda is given and the implementation requires an expected domain, it cannot pick a unique intended type merely from the identity body. An enclosing type annotation can provide the missing information.

## Keep binding and equality distinct

Renaming a bound argument consistently does not change the abstraction. A reduction step, such as applying the identity to 7, can also establish sameness despite different written forms. Substitution must avoid capturing free names: if a replacement has a free name also used by an enclosing binder, rename the binder first. Rule-based explanations reveal which later test should catch an error: a scoping error, a type mismatch, and a failure of definitional equality are not the same diagnosis.

## Exam check

**Q.** Which comparison should accept the expression obtained by consistently renaming the input of the identity lambda? **A.** The comparison of meanings modulo bound-variable renaming, not naïve character-for-character comparison.

**Q.** Why does successful comparison of two candidate types not eliminate the need to check a proposed term? **A.** It only establishes that the two types agree; a separate judgment establishes that the term inhabits one of them.
