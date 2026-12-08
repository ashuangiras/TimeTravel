# Delivery planning questions: Tier 2 first increment

Design-only. No question is open: every strategic and per-Bolt question below was already answered by the owner at an earlier gate or in a standing instruction, and each answer names where it was given. A **Bolt** is one build pass over a piece of the work that ends in something that runs and is verified; the **walking skeleton** is the first slice that runs end to end; **WSJF** ranks work by value, urgency and risk reduction over size.

## Strategic questions

### 1. What should we build first?
[Answer]: The baseline capture (U0) first, then exact rational tempo (U1). Source: the owner's Gate 2 instruction ("keep the 0.4 baseline capture first ... from the unchanged 448c679 source tree before edits") and the Gate 4 selection ("U0 followed by U1 as the first Tier 2 increment").

### 2. Should we score the work with a formal model such as WSJF?
[Answer]: No. The order is mandated by the instruction and the capture guard, and two serial Bolts leave no choice to score. Source: `risk-and-sequencing-rationale.md`.

### 3. How big is one Bolt?
[Answer]: One Unit per Bolt: B1 is U0, B2 is U1. Source: the Gate 4 selection and `unit-of-work.md`.

### 4. Can several Bolts be built at the same time?
[Answer]: No, they are serial. B2 starts only after B1 is merged, because the baseline capture needs the four recorded `src` folders unchanged. Source: Gate 4 dependency analysis (`unit-of-work-dependency.md`, rows 1 and 4).

### 5. Is anything outside this team going to hold us up?
[Answer]: No external dependency. Only the owner's approvals, the pinned toolchain, network access for the clean-delivery check and a machine kept awake. Source: `external-dependency-map.md`.

### 6. What worries you most about this build, so we tackle it early?
[Answer]: The test-data budget, compatibility exceptions and the output bounds: the data fit is measured at B1 before B2 starts; the exceptions are inventoried mechanically; the bounds are derived conservatively and the non-grid case is stated separately. Source: the owner's Gate 6 instruction ("fixture-size estimate and options", "conservative bound for all required exact grid output components", "state separately when non-grid operations can return unrepresentable-value", "inventory the compatibility exceptions") and `implementation-and-verification-plan.md` §5 to §8.

## Per-Bolt questions

### B1 (U0)
- Which Units does this Bolt bundle? [Answer]: U0 only.
- Is it the walking skeleton? [Answer]: No.
- What has to be true for it to count as done? [Answer]: `bolt-plan.md`, B1 Definition of Done.
- What will shipping it tell us that we do not know yet? [Answer]: the measured size of the 0.4 record and whether the data fits the cap.
- Which mob builds it? [Answer]: `aidlc-developer-agent` (AI), the owner approving.

### B2 (U1)
- Which Units does this Bolt bundle? [Answer]: U1 only.
- Is it the walking skeleton? [Answer]: No.
- What has to be true for it to count as done? [Answer]: `bolt-plan.md`, B2 Definition of Done.
- What will shipping it tell us that we do not know yet? [Answer]: whether a new spelling of one field can be added with no struct, decoder or lookup-key change, and whether the output bound holds at the wider range.
- Which mob builds it? [Answer]: `aidlc-developer-agent` (AI), with the quality and architecture-reviewer agents at the checkpoint, the owner approving.

## Construction settings

[Answer]: Construction is not part of this intent (the approved plan skips Code Generation and Build and Test), so no iteration, execution or verification-command choice is recorded here. The implementation intent will use the project's registered local check, `bash scripts/check.sh`, kept unchanged in invocation.
