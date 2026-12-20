# Proof targets: the specification

Part of [the proof targets](proof-targets.md), under the same rules: a proof
is accepted only when `lake build` has zero errors and `#print axioms` shows
nothing beyond `propext`, `Classical.choice` and `Quot.sound`.

## Parts

- [F1 to F3: badges, M3 integrity and authority confinement](proof-targets-spec-badges.md)
- [F4 and F5: the class mask and bounded objects per process](proof-targets-spec-objects.md)
- [F6: noninterference between capsules](proof-targets-spec-noninterference.md)
