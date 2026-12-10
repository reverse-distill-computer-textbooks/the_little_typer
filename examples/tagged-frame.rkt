#lang pie

; Prefix a marker without losing the payload length.
(claim add-marker
  (Pi ((n Nat)) (-> Nat (Vec Nat n) (Vec Nat (add1 n)))))
(define add-marker
  (lambda (n marker payload)
    (vec:: marker payload)))

; A replacement is only defined for a frame with a header.
(claim retag
  (Pi ((n Nat)) (-> Nat (Vec Nat (add1 n)) (Vec Nat (add1 n)))))
(define retag
  (lambda (n marker frame)
    (vec:: marker (tail frame))))

; Same payload for all indices, not just the smoke-test cases below.
(claim retag-keeps-payload
  (Pi ((n Nat) (marker Nat) (frame (Vec Nat (add1 n))))
    (= (Vec Nat n) (tail (retag n marker frame)) (tail frame))))
(define retag-keeps-payload
  (lambda (n marker frame)
    (same (tail frame))))

(check-same (Vec Nat 1) (add-marker 0 7 vecnil) (vec:: 7 vecnil))
(check-same (Vec Nat 3)
  (retag 2 7 (vec:: 2 (vec:: 4 (vec:: 9 vecnil))))
  (vec:: 7 (vec:: 4 (vec:: 9 vecnil))))
