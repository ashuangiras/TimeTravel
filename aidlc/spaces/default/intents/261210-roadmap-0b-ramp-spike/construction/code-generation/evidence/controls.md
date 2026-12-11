## Run controls

CLI build commit: `d80919024f4e7297af274a6fac9f0d13b59e0b78`

| case | rate | q | steps | (a) input-limit steps | requests ok | (b) exact-output refusals | (c) oracle mismatches | min margin bits (ok outputs) | first refusal |
|---|---|---|---|---|---|---|---|---|---|
| control-integers | 48000 | - | 72 | 0 | 469 | 470 | 2 (2 explained, see grid note) | 0.7 | grid bar 30 |
| control-decimals | 48000 | - | 72 | 0 | 334 | 605 | 2 (2 explained, see grid note) | 0.8 | grid bar 18 |
| control-repeated | 48000 | - | 72 | 0 | 941 | 0 | 0 | 103.0 | - |

### Per operation

| case | rate | q | op | ok | (b) refused | (c) mismatch | first refusal bar | ok after first refusal | min margin bits | min margin ratio | oracle digits at first refusal |
|---|---|---|---|---|---|---|---|---|---|---|---|
| control-integers | 48000 | - | resolve-start | 30 | 42 | 0 | 31 | 0 | 5.377 | 41.6 | 39 |
| control-integers | 48000 | - | grid | 27 | 43 | 2 | 30 | 0 | 15.461 | 4.51e+04 | 39 |
| control-integers | 48000 | - | resolve | 29 | 43 | 0 | 30 | 0 | 5.41 | 42.5 | 39 |
| control-integers | 48000 | - | locate | 30 | 42 | 0 | 31 | 0 | 1.526 | 2.88 | 39 |
| control-integers | 48000 | - | offset | 29 | 43 | 0 | 30 | 0 | 5.407 | 42.4 | 39 |
| control-integers | 48000 | - | window | 29 | 43 | 0 | 30 | 0 | 2.383 | 5.21 | 39 |
| control-integers | 48000 | - | count | 72 | 0 | 0 | - | - | 104.42 | 2.71e+31 | - |
| control-integers | 48000 | - | phase | 31 | 41 | 0 | 31 | 1 | 0.684 | 1.61 | 39 |
| control-integers | 48000 | - | unphase | 29 | 43 | 0 | 30 | 0 | 5.407 | 42.4 | 39 |
| control-integers | 48000 | - | coincidence | 30 | 42 | 0 | 31 | 0 | 4.399 | 21.1 | 39 |
| control-integers | 48000 | - | pulses | 29 | 43 | 0 | 30 | 0 | 2.383 | 5.21 | 39 |
| control-integers | 48000 | - | pulse-count | 72 | 0 | 0 | - | - | 104.42 | 2.71e+31 | - |
| control-integers | 48000 | - | reexpress | 30 | 42 | 0 | 30 | 1 | 2.699 | 6.49 | 39 |
| control-decimals | 48000 | - | resolve-start | 18 | 54 | 0 | 19 | 0 | 2.357 | 5.12 | 40 |
| control-decimals | 48000 | - | grid | 15 | 55 | 2 | 18 | 0 | 17.198 | 1.5e+05 | 41 |
| control-decimals | 48000 | - | resolve | 17 | 55 | 0 | 18 | 0 | 2.371 | 5.17 | 40 |
| control-decimals | 48000 | - | locate | 17 | 55 | 0 | 18 | 0 | 5.863 | 58.2 | 40 |
| control-decimals | 48000 | - | offset | 17 | 55 | 0 | 18 | 0 | 0.812 | 1.76 | 42 |
| control-decimals | 48000 | - | window | 17 | 55 | 0 | 18 | 0 | 1.367 | 2.58 | 41 |
| control-decimals | 48000 | - | count | 72 | 0 | 0 | - | - | 104.066 | 2.12e+31 | - |
| control-decimals | 48000 | - | phase | 17 | 55 | 0 | 18 | 0 | 3.799 | 13.9 | 40 |
| control-decimals | 48000 | - | unphase | 17 | 55 | 0 | 18 | 0 | 0.812 | 1.76 | 42 |
| control-decimals | 48000 | - | coincidence | 18 | 54 | 0 | 19 | 0 | 1.637 | 3.11 | 40 |
| control-decimals | 48000 | - | pulses | 18 | 54 | 0 | 19 | 0 | 0.959 | 1.94 | 42 |
| control-decimals | 48000 | - | pulse-count | 72 | 0 | 0 | - | - | 104.066 | 2.12e+31 | - |
| control-decimals | 48000 | - | reexpress | 17 | 55 | 0 | 18 | 0 | 3.96 | 15.6 | 40 |
| control-repeated | 48000 | - | resolve-start | 72 | 0 | 0 | - | - | 104.044 | 2.09e+31 | - |
| control-repeated | 48000 | - | grid | 72 | 0 | 0 | - | - | 104.023 | 2.06e+31 | - |
| control-repeated | 48000 | - | resolve | 72 | 0 | 0 | - | - | 104.026 | 2.06e+31 | - |
| control-repeated | 48000 | - | locate | 72 | 0 | 0 | - | - | 104.036 | 2.08e+31 | - |
| control-repeated | 48000 | - | offset | 72 | 0 | 0 | - | - | 104.037 | 2.08e+31 | - |
| control-repeated | 48000 | - | window | 72 | 0 | 0 | - | - | 104.023 | 2.06e+31 | - |
| control-repeated | 48000 | - | count | 72 | 0 | 0 | - | - | 104.023 | 2.06e+31 | - |
| control-repeated | 48000 | - | phase | 72 | 0 | 0 | - | - | 102.957 | 9.85e+30 | - |
| control-repeated | 48000 | - | unphase | 72 | 0 | 0 | - | - | 104.037 | 2.08e+31 | - |
| control-repeated | 48000 | - | coincidence | 72 | 0 | 0 | - | - | 104.044 | 2.09e+31 | - |
| control-repeated | 48000 | - | pulses | 72 | 0 | 0 | - | - | 104.023 | 2.06e+31 | - |
| control-repeated | 48000 | - | pulse-count | 72 | 0 | 0 | - | - | 104.023 | 2.06e+31 | - |
| control-repeated | 48000 | - | reexpress | 72 | 0 | 0 | - | - | 103.026 | 1.03e+31 | - |

### Smallest margin to 2^127 - 1 per operation (accepted outputs only)

| op | min margin bits | min margin ratio | where |
|---|---|---|---|
| grid | 15.461 | 4.51e+04 | control-integers/48000/qNone |
| resolve | 2.371 | 5.17 | control-decimals/48000/qNone |
| locate | 1.526 | 2.88 | control-integers/48000/qNone |
| offset | 0.812 | 1.76 | control-decimals/48000/qNone |
| window | 1.367 | 2.58 | control-decimals/48000/qNone |
| count | 104.023 | 2.06e+31 | control-repeated/48000/qNone |
| phase | 0.684 | 1.61 | control-integers/48000/qNone |
| unphase | 0.812 | 1.76 | control-decimals/48000/qNone |
| coincidence | 1.637 | 3.11 | control-decimals/48000/qNone |
| pulses | 0.959 | 1.94 | control-decimals/48000/qNone |
| pulse-count | 104.023 | 2.06e+31 | control-repeated/48000/qNone |
| reexpress | 2.699 | 6.49 | control-integers/48000/qNone |
| resolve-start | 2.357 | 5.12 | control-decimals/48000/qNone |
