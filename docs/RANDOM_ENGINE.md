<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Random Engine

## Requirement

The current project constraint is to implement the random-number generation logic internally rather than relying on a ready-made general-purpose random-number library for the transformation decisions.

This requirement does not mean that a home-grown generator is automatically secure. The design must distinguish:
- **Entropy source:** where an unpredictable seed originates.
- **PRNG:** the algorithm that expands the seed into a stream of pseudorandom values.
- **Sampling:** unbiased mapping from generated values to bounded ranges.
- **Decision policy:** how random values select each operation.

## Randomness consumers

1. Step One: select (N) uniformly or according to a yet-to-be-approved distribution over the inclusive range ([lfloor B/2floor,B]).
2. Step Four: generate a digit in the range 1–9, redrawing when it equals the current digit.
3. Step Five: choose one of six operations for each digit.
4. Step Five hexadecimal addition: generate a value from 0 through 15.

## Open design decisions

- Which PRNG algorithm will be implemented?
- Will the seed be obtained from the operating system's cryptographic entropy interface?
- Is a custom PRNG mandatory, or is a standard-library/system entropy source allowed solely for seeding?
- Must the generator be cryptographically secure, or is statistical pseudorandomness sufficient for this non-security transformation?
- How are bounded values sampled without modulo bias?
- Is one generator instance shared across the complete pipeline?
- What is the seed lifecycle and error behavior?
- Will an optional deterministic seed be supported for tests and reproducibility?
- What probability distribution applies to Step Five's six choices?

## Implementation constraints

- Never label an unreviewed custom PRNG cryptographically secure.
- Do not use modulo reduction where it introduces unacceptable bias.
- Keep the generator behind a narrow interface so it can be replaced without rewriting pipeline stages.
- Tests must support deterministic injected values or a deterministic test generator.
- Production entropy acquisition failure must be reported; do not silently fall back to a predictable seed.

## Rust dependency direction

A system entropy interface such as `getrandom` may be considered for obtaining seed material, while the PRNG and bounded sampling logic remain custom. This is a proposal, not an approved final dependency decision.
