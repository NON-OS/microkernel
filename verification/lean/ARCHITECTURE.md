# NONOS Lean proof architecture

The `verification/lean` tree is the specification and proof layer of the NONOS
microkernel. It is a Lean 4 development, built with `lake`, that states the
kernel security properties as theorems and proves them by machine. A clean
`lake build` means every theorem in the tree has been checked by the kernel of Lean.
Nothing is left as `sorry`, and the axiom closure of every flagship theorem is
printed as evidence, so a reader can see exactly what each proof rests on.

The sections below say how the layer is put together, what it proves, and
what it deliberately does not. The style is the classic one of kernel verification: an
abstract specification, a model close to the running machine, and refinement
between them, with the trusted computing base named rather than hidden.

## Parts

- [The stack, and the layers in the l4v sense](ARCHITECTURE-layers.md)
- [The guarantee families, and the axiom discipline](ARCHITECTURE-guarantees.md)
- [How it is checked, how to reproduce it, and its scope](ARCHITECTURE-checking.md)
