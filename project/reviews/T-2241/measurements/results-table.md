# The results, mark by mark

Made by `results-table.py` from `marks-1.out` and `cost-1.out`, and the last part from the diagnostic's outputs. Never
edited by hand: the script is run again. The marks are those of `README.md`, part 6.4.

549 results. Not reached: none. Void: none, since no instrument check (IC1 to IC7) failed.

| | Not passed |
|---|---|
| W1 | K0-7, P4, E1, E2, E3, E4, E5, EN, F1, F2, N1, N2, N3, D1, T3 |
| W2 | K0-7, P4, E1, E2, E3, EN, F1, F2, F4, F5, T3 |
| W2n | K0-7, P3, P4, EN, F1, F3, F4, F5 |
| W3 | K0-7, P3, P4, EN, F1 |
| read once for all | P5 |

## Read once for all four options

| Mark | What is measured | Pass mark | Result |
|---|---|---|---|
| K0-1 | at rest: a suspension length from 0.13 m | at most 0.001 | 0 m |
| K0-1 | at rest: a hard point from 0.45 m up | at most 0.002 | 0 m |
| K0-4b | the length after a plate at 0.01 m, from 0.05 m | at most 0.0002 | 0 m |
| K0-4b | the contact point, from the plate | at most 0.0002 | 0 m |
| K0-2 | a ray down behind a block's face, from h | at most 0.0001 | 0 m |
| K0-3 | the sweep's axis from the library's axle | at most 0.00001 | 0 |
| K0-5 | ticks a sweep answered on a block | at most 0 | 0 ticks |
| K0-5 | ticks a sweep answered on the Row | at most 0 | 0 ticks |
| K0-4 | a length from the one asked, clamped | at most 0.0002 | 0 m |
| K0-4 | a contact point from its place | at most 0.0002 | 0 m |
| K0-4 | a normal from the plate's | at most 0.0001 | 0 |
| K0-4 | plates the library's ray missed | at most 0 | 0 |
| K0-8 | runs that did not start as written | at most 0 | 0 runs |
| IC1 | g at rest on the flat, from 0 | at most 0.002 | 0 m |
| IC1 | g at rest on Top(0.12), from 0.12 | at most 0.002 | 0 m |
| IC2 | wheels that stand on the kerb at rest on Top(0.12) | at least 4 | 4 |
| IC2 | wheels that stand on it at rest on the flat | at most 0 | 0 |
| IC3 | the energy above its first value, coasting | at most 1 | 0 J |
| IC3 | its fall over 170.7 N times the way driven | at least 0.9 | 1.01383 |
| IC3 | its fall over 170.7 N times the way driven | at most 1.15 | 1.01383 |
| IC4 | the speed cost between two flat runs | at most 0 | 0 m/s |
| IC5 | the overlap placed at 0.010 m, from it | at most 0.001 | 0 m |
| IC6 | a wheel's shortening with no strip | at most 0.002 | 0.00006 m |
| U1 | runs with a number that is not finite | at most 0 | 0 runs |
| P5 | an edge at a joint: poses whose answer or facts differ | at most 0 | **FAIL** 3 |
| P5 | an edge at a joint: s_sw's largest difference | at most 0.0005 | **FAIL** 0.0032 m |
| P5 | an edge at a joint: p_c's largest difference | at most 0.001 | **FAIL** 0.00833 m |
| P5 | an edge at a joint: the normal's largest difference | at most 0.002 | **FAIL** 0.0942 |
| P5 | an edge at a joint: control, 0.001 m higher is told | at least 0.9 | 0.922 |
| P5 | a face at a joint: poses whose answer or facts differ | at most 0 | **FAIL** 74 |
| P5 | a face at a joint: s_sw's largest difference | at most 0.0005 | **FAIL** 0.08572 m |
| P5 | a face at a joint: p_c's largest difference | at most 0.001 | **FAIL** 0.1923 m |
| P5 | a face at a joint: the normal's largest difference | at most 0.002 | **FAIL** 0.98608 |
| P5 | a face at a joint: control, 0.001 m higher is told | at least 0.9 | 0.9498 |

## By option

The last column is 6.5, point 4: which option, or which control run, failed the mark. "Nothing" means that the mark was
not shown to tell options apart.

| Mark | What is measured | Pass mark | W1 | W2 | W2n | W3 | What failed it |
|---|---|---|---|---|---|---|---|
| K0-6 | the turning rate's change from the pushes', ticks 6 to 11 | at most 0.0025 |  |  | 0.00099 rad/s | 0.00099 rad/s | the control: the library's points |
| K0-6 | control: with the library's points | at least 0.007 |  |  | 0.02926 rad/s | 0.02926 rad/s | is a control |
| K0-7 | E2: the normal from the line to the axle | at most 1 | **FAIL** 2.91185 ° | **FAIL** 4.41094 ° | **FAIL** 1.94822 ° | **FAIL** 1.94822 ° | W1, W2, W2n, W3 |
| K0-7 | F1: the normal's part along the kerb | at most 0.02 | 0.00019 | 0.00019 | 0.00015 | 0.00037 | nothing |
| K0-7 | F1: the normal's part along the rim | at most 0.02 | **FAIL** 0.0269 | **FAIL** 0.03613 | **FAIL** 0.07056 | **FAIL** 0.10554 | W1, W2, W2n, W3 |
| IC7 | E2: the first touch from the tick worked out | at most 1 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| IC7 | F4: the first touch, from the tick of the placing | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| IC7 | FL1: a first touch is reported | at most 0 | 0 | 0 | 0 | 0 | nothing |
| IC7 | K0-5 on a block: a first touch is reported | at most 0 | 0 | 0 | 0 | 0 | nothing |
| FL1 | ticks that differ from today's lines | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control, FLc |
| FL2 | ticks that differ from today's lines | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control, FLc |
| FL3 | ticks that differ from today's lines | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control, FLc |
| FL4 | ticks that differ from today's lines | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control, FLc |
| FLc | ticks that differ from W1 with a kerb | at least 1 |  | 1065 ticks | 1065 ticks | 1065 ticks | is a control |
| SA1 | E2 0.120 m: ticks that differ | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control: 0.001 m/s faster |
| SA1 | E5 30° 15 km/h: ticks that differ | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control: 0.001 m/s faster |
| SA1 | D1: ticks that differ | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control: 0.001 m/s faster |
| SA1 | F1: ticks that differ | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control: 0.001 m/s faster |
| SA1 | N1 50 km/h 0/8: ticks that differ | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control: 0.001 m/s faster |
| SA1 | FLc: ticks that differ | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control: 0.001 m/s faster |
| SA1 | Row: ticks that differ | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the control: 0.001 m/s faster |
| SA1 | control: 0.001 m/s faster, ticks that differ | at least 1 | 181 ticks | 181 ticks | 181 ticks | 181 ticks | is a control |
| SA2 | E2 0.120 m: ticks that differ after each snapshot | at most 0 | 0 ticks / 0 ticks | 0 ticks / 0 ticks | 0 ticks / 0 ticks | 0 ticks / 0 ticks | nothing |
| SA2 | D1: ticks that differ after each snapshot | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| SA2 | F1: ticks that differ after each snapshot | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| SA2 | FLc: ticks that differ after each snapshot | at most 0 | 0 ticks / 0 ticks / 0 ticks / 0 ticks / 0 ticks | 0 ticks / 0 ticks / 0 ticks / 0 ticks / 0 ticks | 0 ticks / 0 ticks / 0 ticks / 0 ticks / 0 ticks | 0 ticks / 0 ticks / 0 ticks / 0 ticks / 0 ticks | nothing |
| SA2 | Row: ticks that differ after each snapshot | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| C1 | the median above today's lines | at most 5 | 0.39819 µs | 0.41122 µs | 0.41811 µs | 0.41034 µs | nothing |
| C2 | the median on the Row | at most 50 | 4.44356 µs | 4.48961 µs | 4.48716 µs | 4.47414 µs | nothing |
| C3 | the share of ticks with an edge fact | at least 1/3 | 0.59028 | 0.59028 | 0.59306 | 0.59306 | nothing |
| C3 | the median of those ticks | at most 50 | 11.542 µs | 11.792 µs | 10.959 µs | 10.875 µs | nothing |
| C7 | the median tick above today's lines | at most 5 | 0.541 µs | 0.541 µs | 0.541 µs | 0.541 µs | nothing |
| U1 | the largest pitch or roll of a run of a gate or a mark | at most 20 | 4.94034 ° | 4.94034 ° | 4.94034 ° | 4.94034 ° | nothing |
| U1 | C1 flat: every number finite | at least 1 | 1 | 1 | 1 | 1 | nothing |
| U1 | C1 flat: the largest pitch or roll | at most 20 | 0.00879 ° | 0.00879 ° | 0.00879 ° | 0.00879 ° | nothing |
| U1 | C2 Row: every number finite | at least 1 | 1 | 1 | 1 | 1 | nothing |
| U1 | C2 Row: the largest pitch or roll | at most 20 | 4.94034 ° | 4.94034 ° | 4.94034 ° | 4.94034 ° | nothing |
| U1 | FL4 district: every number finite | at least 1 | 1 | 1 | 1 | 1 | nothing |
| U1 | FL4 district: the largest pitch or roll | at most 20 | 1.0419 ° | 1.0419 ° | 1.0419 ° | 1.0419 ° | nothing |
| U1 | C3 Washboard: every number finite | at least 1 | 1 | 1 | 1 | 1 | nothing |
| U1 | C3 Washboard: the largest pitch or roll | at most 20 | 0.08197 ° | 0.27614 ° | 1.89732 ° | 1.89732 ° | nothing |
| T1 | wheel-ticks with another standing fact | at most 0 | 0 | 0 | 0 | 0 | nothing |
| T2 | wheel-ticks with another edge fact | at most 0 | 0 | 0 | 0 | 0 | nothing |
| P1 | the largest distance between the two cars | at most 0.001 | 0 m | 0 m | 0 m | 0 m | nothing |
| P1 | the largest difference of heading | at most 0.01 | 0 ° | 0 ° | 0 ° | 0 ° | nothing |
| P1 | ticks with other facts | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| P1 | ticks with an edge fact in either | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| P2 | the largest distance between the two cars | at most 0.001 | 0 m | 0 m | 0 m | 0 m | nothing |
| P2 | the largest difference of heading | at most 0.01 | 0 ° | 0 ° | 0 ° | 0 ° | nothing |
| P2 | ticks with other facts | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| P2 | ticks with an edge fact in either | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| P3 | the largest distance between the two cars | at most 0.005 | 0 m | 0.00005 m | **FAIL** 0.0296 m | **FAIL** 0.0296 m | W2n, W3 |
| P3 | the largest difference of heading | at most 0.05 | 0 ° | 0.00009 ° | 0.0025 ° | 0.0025 ° | nothing |
| P3 | a front wheel's first stand, ticks apart | at most 1 | 0 ticks | 0 ticks | 1 ticks | 1 ticks | nothing |
| P3 | facts that name another border | at most 0 | 0 | 0 | 0 | 0 | nothing |
| P4 | the largest distance between the two cars | at most 0.005 | 0 m | **FAIL** 0.01103 m | **FAIL** 0.90153 m | **FAIL** 1.34961 m | W2, W2n, W3 |
| P4 | the largest difference of heading | at most 0.05 | 0 ° | **FAIL** 0.14054 ° | **FAIL** 0.76399 ° | **FAIL** 0.74989 ° | W2, W2n, W3 |
| P4 | a right wheel's first edge fact, ticks apart | at most 1 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | nothing |
| P4 | facts that name another border | at most 0 | 0 | 0 | 0 | 0 | nothing |
| P4 | wheel-ticks with the standing fact in either | at most 0 | **FAIL** 310 | **FAIL** 18 | 0 | 0 | W1, W2 |
| MG1 | ticks that differ from today's lines | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the two controls |
| MG1 | front wheels with the edge fact at the placing | at least 2 | 2 | 2 | 2 | 2 | the two controls |
| MG1 | control: today's lines, ticks the car moves otherwise on the moving slab | at least 1 | 30 ticks | 30 ticks | 30 ticks | 30 ticks | is a control |
| MG1 | ticks that used plates | at most 0 |  | 0 ticks | 0 ticks | 0 ticks | the two controls |
| MG1 | ticks given back otherwise than where a sweep answered | at most 0 |  | 0 ticks | 0 ticks | 0 ticks | the two controls |
| MG1 | the tick of the placing is given back | at least 1 |  | 1 | 1 | 1 | the two controls |
| MG1 | control: with a fixed slab, ticks that differ from today's lines | at least 1 |  | 31 ticks | 31 ticks | 31 ticks | is a control |
| MG2 | ticks that differ from today's lines | at most 0 | 0 ticks | 0 ticks | 0 ticks | 0 ticks | the two controls |
| MG2 | front wheels with the edge fact at the placing | at least 2 | 2 | 2 | 2 | 2 | the two controls |
| MG2 | control: today's lines, ticks the car moves otherwise on the moving slab | at least 1 | 30 ticks | 30 ticks | 30 ticks | 30 ticks | is a control |
| MG2 | ticks that used plates | at most 0 |  | 0 ticks | 0 ticks | 0 ticks | the two controls |
| MG2 | ticks given back otherwise than where a sweep answered | at most 0 |  | 0 ticks | 0 ticks | 0 ticks | the two controls |
| MG2 | the tick of the placing is given back | at least 1 |  | 1 | 1 | 1 | the two controls |
| MG2 | control: with a fixed slab, ticks that differ from today's lines | at least 1 |  | 31 ticks | 31 ticks | 31 ticks | is a control |
| E1 | ticks a front wheel stands on 0.08 m at 3 km/h | at most 0 | **FAIL** 254 ticks | **FAIL** 254 ticks | 0 ticks | 0 ticks | W1, W2 |
| E1 | ticks a front wheel stands on 0.12 m at 3 km/h | at most 0 | **FAIL** 247 ticks | **FAIL** 254 ticks | 0 ticks | 0 ticks | W1, W2 |
| E2 | ticks from first touch to both front wheels on 0.08 m | at most 60 | 3 ticks | 3 ticks | 3 ticks | 3 ticks | nothing |
| E2 | the speed 0.08 m costs at 15 km/h | at least 0.1 | **FAIL** 0.0008 m/s | **FAIL** 0.00158 m/s | 0.28386 m/s | 0.28386 m/s | W1, W2 |
| E2 | the speed 0.08 m costs at 15 km/h | at most 1.05 | 0.0008 m/s | 0.00158 m/s | 0.28386 m/s | 0.28386 m/s | nothing |
| E2 | ticks from first touch to both front wheels on 0.12 m | at most 60 | 10 ticks | 8 ticks | 5 ticks | 5 ticks | nothing |
| E2 | the speed 0.12 m costs at 15 km/h | at least 0.15 | **FAIL** -0.00034 m/s | **FAIL** 0.00241 m/s | 0.32433 m/s | 0.32433 m/s | W1, W2 |
| E2 | the speed 0.12 m costs at 15 km/h | at most 1.05 | -0.00034 m/s | 0.00241 m/s | 0.32433 m/s | 0.32433 m/s | nothing |
| E3 | the largest loss of speed in a tick, 5 km/h | at least 5 | **FAIL** 0.1549 m/s² | **FAIL** 0.16756 m/s² | 10.87094 m/s² | 10.87094 m/s² | W1, W2 |
| E3 | the largest loss of speed in a tick, 5 km/h | at most 15.5 | 0.1549 m/s² | 0.16756 m/s² | 10.87094 m/s² | 10.87094 m/s² | nothing |
| E4 | E1 0.12 m: the lift asked from the rigid wheel's | at most 0.007 | **FAIL** 0.11987 m | 0.0012 m | 0.00134 m | 0.00134 m | W1 |
| E4 | E2 0.12 m: the lift asked from the rigid wheel's | at most 0.007 | **FAIL** 0.11672 m | 0.00257 m | 0.00065 m | 0.00065 m | W1 |
| E5 | 45°, 2 km/h: ticks the right front wheel stands | at most 0 | **FAIL** 217 ticks | 0 ticks | 0 ticks | 0 ticks | W1 |
| E5 | 45°, 15 km/h: ticks from first touch until it stands | at most 60 | 13 ticks | 9 ticks | 5 ticks | 5 ticks | nothing |
| E5 | 30°, 2 km/h: ticks the right front wheel stands | at most 0 | **FAIL** 217 ticks | 0 ticks | 0 ticks | 0 ticks | W1 |
| E5 | 30°, 15 km/h: ticks from first touch until it stands | at most 60 | 14 ticks | 9 ticks | 6 ticks | 6 ticks | nothing |
| EN | E1 0.08 m: the energy's largest rise | at most 100 | **FAIL** 832.99293 J | **FAIL** 724.21972 J | 92.15962 J | 92.15962 J | W1, W2 |
| EN | E1 0.12 m: the energy's largest rise | at most 100 | **FAIL** 1224.36402 J | **FAIL** 1117.89679 J | **FAIL** 120.5406 J | **FAIL** 120.5406 J | W1, W2, W2n, W3 |
| EN | E2 0.08 m: the energy's largest rise | at most 100 | **FAIL** 822.98533 J | **FAIL** 816.9939 J | **FAIL** 188.13351 J | **FAIL** 188.13351 J | W1, W2, W2n, W3 |
| EN | E2 0.12 m: the energy's largest rise | at most 100 | **FAIL** 1343.7649 J | **FAIL** 1308.71476 J | **FAIL** 621.40143 J | **FAIL** 621.40143 J | W1, W2, W2n, W3 |
| EN | E5 45°, 2 km/h: the energy's largest rise | at most 100 | **FAIL** 574.09846 J | **FAIL** 496.0411 J | 46.25364 J | 46.25364 J | W1, W2 |
| EN | E5 45°, 15 km/h: the energy's largest rise | at most 100 | **FAIL** 827.57333 J | **FAIL** 885.50926 J | **FAIL** 157.81292 J | **FAIL** 157.81292 J | W1, W2, W2n, W3 |
| EN | E5 30°, 2 km/h: the energy's largest rise | at most 100 | **FAIL** 559.57297 J | **FAIL** 495.88094 J | 49.49412 J | 49.49412 J | W1, W2 |
| EN | E5 30°, 15 km/h: the energy's largest rise | at most 100 | **FAIL** 963.36467 J | **FAIL** 953.21272 J | **FAIL** 191.48228 J | **FAIL** 191.48228 J | W1, W2, W2n, W3 |
| EN | F1: the energy's largest rise | at most 100 | **FAIL** 330.72448 J | **FAIL** 566.64197 J | 89.71883 J | 0 J | W1, W2 |
| F6 | E1 0.08 m: the largest jolt in a tick | at most 0.66 | 0.05478 m/s | 0.34286 m/s | 0.11296 m/s | 0.11296 m/s | nothing |
| F6 | E1 0.12 m: the largest jolt in a tick | at most 0.66 | 0.05478 m/s | 0.02701 m/s | 0.15431 m/s | 0.15431 m/s | nothing |
| F6 | E2 0.08 m: the largest jolt in a tick | at most 0.66 | 0.05523 m/s | 0.04946 m/s | 0.21787 m/s | 0.21787 m/s | nothing |
| F6 | E2 0.12 m: the largest jolt in a tick | at most 0.66 | 0.05492 m/s | 0.05894 m/s | 0.26072 m/s | 0.26072 m/s | nothing |
| F6 | E5 45°, 2 km/h: the largest jolt in a tick | at most 0.66 | 0.03492 m/s | 0.18491 m/s | 0.10405 m/s | 0.10405 m/s | nothing |
| F6 | E5 45°, 15 km/h: the largest jolt in a tick | at most 0.66 | 0.49899 m/s | 0.04227 m/s | 0.25988 m/s | 0.25988 m/s | nothing |
| F6 | E5 30°, 2 km/h: the largest jolt in a tick | at most 0.66 | 0.03492 m/s | 0.16635 m/s | 0.1318 m/s | 0.1318 m/s | nothing |
| F6 | E5 30°, 15 km/h: the largest jolt in a tick | at most 0.66 | 0.54557 m/s | 0.06274 m/s | 0.42059 m/s | 0.42059 m/s | nothing |
| F6 | F1: the largest jolt in a tick | at most 0.66 | 0.33738 m/s | 0.33511 m/s | 0.30395 m/s | 0.09731 m/s | nothing |
| F6 | E3: the largest jolt in a tick | at most 0.66 | 0.05473 m/s | 0.03781 m/s | 0.19379 m/s | 0.19379 m/s | nothing |
| F1 | the highest g of a right wheel | at most 0.03 | **FAIL** 0.11999 m | **FAIL** 0.11987 m | **FAIL** 0.08094 m | **FAIL** 0.08749 m | W1, W2, W2n, W3 |
| F2 | the largest overlap | at most 0.02 | **FAIL** 0.13619 m | **FAIL** 0.12117 m | 0.00001 m | 0.00214 m | W1, W2 |
| F3 | the speed away above the speed toward | at most 0.02 | -0.29215 m/s | -0.03583 m/s | **FAIL** 0.25915 m/s | -0.18458 m/s | W2n |
| F4 | the largest speed of a car at rest | at most 0.01 | 0 m/s | **FAIL** 0.10954 m/s | **FAIL** 0.12983 m/s | 0 m/s | W2, W2n |
| F4 | the energy above its value before the move | at most 1 | 0.00017 J | **FAIL** 437.38805 J | **FAIL** 437.38805 J | 0.00025 J | W2, W2n |
| F4 | the overlap's growth | at most 0.001 | 0 m | **FAIL** 0.00328 m | **FAIL** 0.0033 m | 0 m | W2, W2n |
| F5 | the speed away of a wheel that is leaving | at most 0.21 | 0.2 m/s | 0.2 m/s | **FAIL** 0.35929 m/s | 0.2 m/s | W2n |
| F5 | the overlap's growth | at most 0.001 | 0 m | **FAIL** 0.0036 m | **FAIL** 0.00116 m | 0 m | W2, W2n |
| N1 | phases of 8 in which both front wheels shorten by 0.01 m | at least 8 | **FAIL** 5 | 8 | 8 | 8 | W1 |
| N2 | phases of 8 in which both front wheels shorten by 0.01 m | at least 8 | **FAIL** 3 | 8 | 8 | 8 | W1 |
| N3 | phases of 8 in which both front wheels shorten by 0.005 m | at least 8 | **FAIL** 1 | 8 | 8 | 8 | W1 |
| D1 | the largest change of a front wheel's g in a tick | at most 0.07 | **FAIL** 0.12 m | 0.04278 m | 0.04242 m | 0.04242 m | W1 |
| T3 | E1: front wheels with the edge fact | at least 2 | 2 | 2 | 2 | 2 | nothing |
| T3 | E1: wheel-ticks with the standing fact | at most 0 | **FAIL** 508 | **FAIL** 510 | 0 | 0 | W1, W2 |
| T3 | E2: front wheels with the edge fact and later the standing | at least 2 | 2 | 2 | 2 | 2 | nothing |
| T3 | F1: ticks the right front wheel has the edge fact | at least 1 | 42 | 181 | 16 | 140 | nothing |
| T3 | F1: wheel-ticks with the standing fact | at most 0 | **FAIL** 155 | **FAIL** 9 | 0 | 0 | W1, W2 |
| T3 | FL1: wheel-ticks with either fact | at most 0 | 0 | 0 | 0 | 0 | nothing |

## Not shown to tell options apart

Gates and behaviour marks that no option and no control run failed. They count as passed, and none may be given as a
reason for one option over another.

- SA2: every row.
- C1: every row.
- C2: every row.
- C3: every row.
- C7: every row.
- U1: the largest pitch or roll of a run of a gate or a mark (at most 20); C1 flat: every number finite (at least 1); C1 flat: the largest pitch or roll (at most 20); C2 Row: every number finite (at least 1); C2 Row: the largest pitch or roll (at most 20); FL4 district: every number finite (at least 1); FL4 district: the largest pitch or roll (at most 20); C3 Washboard: every number finite (at least 1); C3 Washboard: the largest pitch or roll (at most 20).
- T1: every row.
- T2: every row.
- P1: every row.
- P2: every row.
- P3: the largest difference of heading (at most 0.05); a front wheel's first stand, ticks apart (at most 1); facts that name another border (at most 0).
- P4: a right wheel's first edge fact, ticks apart (at most 1); facts that name another border (at most 0).
- E2: ticks from first touch to both front wheels on 0.08 m (at most 60); the speed 0.08 m costs at 15 km/h (at most 1.05); ticks from first touch to both front wheels on 0.12 m (at most 60); the speed 0.12 m costs at 15 km/h (at most 1.05).
- E3: the largest loss of speed in a tick, 5 km/h (at most 15.5).
- E5: 45°, 15 km/h: ticks from first touch until it stands (at most 60); 30°, 15 km/h: ticks from first touch until it stands (at most 60).
- F6: every row.
- T3: E1: front wheels with the edge fact (at least 2); E2: front wheels with the edge fact and later the standing (at least 2); F1: ticks the right front wheel has the edge fact (at least 1); FL1: wheel-ticks with either fact (at most 0).

## The diagnostic: where the failures come from

No option's result (README.md, the parts added on 2026-12-09). The plan's sweep is the library's cast against whole
boxes. "Cut" is the library's cast against no more of each box than lies within 0.6 m of the wheel (`near-1.out`).
"Exact" is the reference in the cast's place (`exact-2.out`).

| Not passed | the plan's sweep | cut | exact |
|---|---|---|---|
| W1 | K0-7, P4, E1, E2, E3, E4, E5, EN, F1, F2, N1, N2, N3, D1, T3 | P4, E1, E2, E3, E4, E5, EN, F1, F2, N1, N2, N3, D1, T3 | P4, E1, E2, E3, E4, E5, EN, F1, F2, N1, N2, N3, D1, T3 |
| W2 | K0-7, P4, E1, E2, E3, EN, F1, F2, F4, F5, T3 | P4, E1, E2, E3, EN, F1, F2, F4, T3 | P4, E1, E2, E3, EN, F1, F2, F4, T3 |
| W2n | K0-7, P3, P4, EN, F1, F3, F4, F5 | P3, P4, EN, F1, F3, F4, F5 | EN, F1, F3, F4, F5 |
| W3 | K0-7, P3, P4, EN, F1 | P3, P4, EN | EN |
| read once for all | P5 | P5 | nothing |

The marks whose result is not the same in all three:

| Mark | What is measured | Pass mark | Option | the plan's sweep | cut | exact |
|---|---|---|---|---|---|---|
| K0-7 | E2: the normal from the line to the axle | at most 1 | W1 | **FAIL** 2.91185 ° | 0.72521 ° | 0.00001 ° |
| K0-7 | E2: the normal from the line to the axle | at most 1 | W2 | **FAIL** 4.41094 ° | 0.41795 ° | 0.00001 ° |
| K0-7 | E2: the normal from the line to the axle | at most 1 | W2n | **FAIL** 1.94822 ° | 0.13168 ° | 0.00001 ° |
| K0-7 | E2: the normal from the line to the axle | at most 1 | W3 | **FAIL** 1.94822 ° | 0.13168 ° | 0.00001 ° |
| K0-7 | F1: the normal's part along the rim | at most 0.02 | W1 | **FAIL** 0.0269 | 0.00597 | 0 |
| K0-7 | F1: the normal's part along the rim | at most 0.02 | W2 | **FAIL** 0.03613 | 0.01086 | 0 |
| K0-7 | F1: the normal's part along the rim | at most 0.02 | W2n | **FAIL** 0.07056 | 0.00329 | 0 |
| K0-7 | F1: the normal's part along the rim | at most 0.02 | W3 | **FAIL** 0.10554 | 0.00505 | 0 |
| P3 | the largest distance between the two cars | at most 0.005 | W2n | **FAIL** 0.0296 m | **FAIL** 0.01118 m | 0 m |
| P3 | the largest distance between the two cars | at most 0.005 | W3 | **FAIL** 0.0296 m | **FAIL** 0.01118 m | 0 m |
| P4 | the largest distance between the two cars | at most 0.005 | W2 | **FAIL** 0.01103 m | 0.00258 m | 0 m |
| P4 | the largest distance between the two cars | at most 0.005 | W2n | **FAIL** 0.90153 m | **FAIL** 0.01606 m | 0.00003 m |
| P4 | the largest distance between the two cars | at most 0.005 | W3 | **FAIL** 1.34961 m | **FAIL** 1.49536 m | 0 m |
| P4 | the largest difference of heading | at most 0.05 | W2 | **FAIL** 0.14054 ° | **FAIL** 0.07497 ° | 0 ° |
| P4 | the largest difference of heading | at most 0.05 | W2n | **FAIL** 0.76399 ° | **FAIL** 0.14548 ° | 0.00001 ° |
| P4 | the largest difference of heading | at most 0.05 | W3 | **FAIL** 0.74989 ° | **FAIL** 0.41123 ° | 0 ° |
| P5 | an edge at a joint: poses whose answer or facts differ | at most 0 | all | **FAIL** 3 | 0 | 0 |
| P5 | an edge at a joint: s_sw's largest difference | at most 0.0005 | all | **FAIL** 0.0032 m | 0.00009 m | 0 m |
| P5 | an edge at a joint: p_c's largest difference | at most 0.001 | all | **FAIL** 0.00833 m | **FAIL** 0.00198 m | 0 m |
| P5 | an edge at a joint: the normal's largest difference | at most 0.002 | all | **FAIL** 0.0942 | **FAIL** 0.021 | 0 |
| P5 | a face at a joint: poses whose answer or facts differ | at most 0 | all | **FAIL** 74 | 0 | 0 |
| P5 | a face at a joint: s_sw's largest difference | at most 0.0005 | all | **FAIL** 0.08572 m | **FAIL** 0.04707 m | 0 m |
| P5 | a face at a joint: p_c's largest difference | at most 0.001 | all | **FAIL** 0.1923 m | **FAIL** 0.07187 m | 0 m |
| P5 | a face at a joint: the normal's largest difference | at most 0.002 | all | **FAIL** 0.98608 | **FAIL** 0.91538 | 0 |
| F1 | the highest g of a right wheel | at most 0.03 | W3 | **FAIL** 0.08749 m | 0 m | 0 m |
| F4 | the overlap's growth | at most 0.001 | W2 | **FAIL** 0.00328 m | 0 m | 0 m |
| F4 | the overlap's growth | at most 0.001 | W2n | **FAIL** 0.0033 m | 0 m | 0 m |
| F5 | the overlap's growth | at most 0.001 | W2 | **FAIL** 0.0036 m | 0 m | 0 m |
| F5 | the overlap's growth | at most 0.001 | W2n | **FAIL** 0.00116 m | 0 m | 0 m |

### How far a sweep is from the reference

P5's poses: 1,000 at an edge and 1,000 at a face, one solid each (`cast-1.out`; the last two pairs of rows `pace-1.out`).
Lengths in metres, angles in degrees; each largest difference is over the poses in which both find a contact.

| The way, and the solid along the kerb by its depth | Contacts of both; of it alone; of the reference alone | s_sw off by more than 0.0005; by more than EPS | s_sw: median, 95th centile, largest | Normal: median, 95th, largest | p_c: median, 95th, largest |
|---|---|---|---|---|---|
| the plan's sweep, an edge, 120 x 4 m | 1000; 0; 0 | 275; 90 | 0.000054 0.006591 0.012780 | 0.759865 8.565557 17.391085 | 0.000000 0.000056 0.008359 |
| the plan's sweep, a face, 120 x 4 m | 812; 57; 0 | 537; 349 | 0.002675 0.065654 0.232002 | 1.013442 11.370014 87.585197 | 0.007555 0.089702 0.290656 |
| the plan's sweep, an edge, 40 x 40 m | 1000; 0; 0 | 181; 0 | 0.000022 0.001751 0.003983 | 0.383182 3.750853 7.417450 | 0.000000 0.000025 0.009104 |
| the plan's sweep, a face, 40 x 40 m | 812; 8; 0 | 377; 161 | 0.000374 0.027340 0.084383 | 0.439806 3.486037 84.980873 | 0.001421 0.034739 0.149548 |
| the plan's sweep, an edge, 40 x 4 m | 1000; 0; 0 | 166; 0 | 0.000020 0.001963 0.003631 | 0.438565 4.176912 7.951748 | 0.000000 0.000071 0.005652 |
| the plan's sweep, a face, 40 x 4 m | 812; 14; 0 | 384; 168 | 0.000395 0.023534 0.077830 | 0.452051 4.036077 84.181587 | 0.001358 0.039936 0.123097 |
| the plan's sweep, an edge, 12 x 4 m | 1000; 0; 0 | 61; 0 | 0.000012 0.000557 0.001364 | 0.263571 2.161948 4.062664 | 0.000000 0.000007 0.007824 |
| the plan's sweep, a face, 12 x 4 m | 812; 2; 0 | 309; 93 | 0.000166 0.009096 0.042500 | 0.286438 1.823899 63.714916 | 0.000638 0.011899 0.078069 |
| the plan's sweep, an edge, 4 x 4 m | 1000; 0; 0 | 1; 0 | 0.000005 0.000200 0.000546 | 0.170233 1.344705 2.345790 | 0.000000 0.000002 0.003839 |
| the plan's sweep, a face, 4 x 4 m | 812; 1; 0 | 240; 32 | 0.000073 0.003853 0.021059 | 0.154104 0.979251 21.099821 | 0.000237 0.004238 0.018109 |
| the plan's sweep, an edge, 1.2 x 4 m | 1000; 0; 0 | 0; 0 | 0.000002 0.000060 0.000110 | 0.122465 0.767174 1.428489 | 0.000000 0.000001 0.004383 |
| the plan's sweep, a face, 1.2 x 4 m | 812; 0; 0 | 95; 0 | 0.000024 0.000863 0.004746 | 0.093919 0.506387 3.720731 | 0.000084 0.001085 0.005844 |
| the plan's sweep, an edge, 1.2 x 1.2 m | 1000; 0; 0 | 0; 0 | 0.000002 0.000058 0.000108 | 0.118738 0.751049 1.456473 | 0.000000 0.000001 0.003795 |
| the plan's sweep, a face, 1.2 x 1.2 m | 812; 0; 0 | 110; 0 | 0.000021 0.000980 0.004692 | 0.083462 0.484255 9.783103 | 0.000073 0.001114 0.005254 |
| the quick arithmetic, an edge, 40 x 40 m | 1000; 0; 0 | 0; 0 | 0.000000 0.000000 0.000000 | 0.000003 0.000009 0.000017 | 0.000000 0.000000 0.000000 |
| the cut box, an edge, 40 x 40 m | 1000; 0; 0 | 0; 0 | 0.000003 0.000061 0.000132 | 0.126246 0.791424 1.404086 | 0.000001 0.000001 0.002786 |
| the quick arithmetic, a face, 120 x 4 m | 812; 0; 0 | 0; 0 | 0.000000 0.000000 0.000000 | 0.000001 0.000003 0.000019 | 0.000000 0.000000 0.000004 |
| the cut box, a face, 120 x 4 m | 812; 0; 0 | 105; 1 | 0.000017 0.000977 0.005387 | 0.086247 0.538476 3.497166 | 0.000062 0.001047 0.005202 |

- The reference itself against plain points, an edge: contacts compared; the reference from the points, the largest: 100; 0.0000077 m: within 0.1 mm.
- The reference itself against plain points, a face: contacts compared; the reference from the points, the largest: 81; 0.0000235 m: within 0.1 mm.

### The time of one sweep

Microseconds (`pace-1.out`): the median, the least and the most of nine passes over 1,000 poses, in turns.

| | Time |
|---|---|
| an edge, 40 x 40 m: the plan's, the library's cast | 1.849 1.810 1.928 |
| an edge, 40 x 40 m: the cut box | 1.726 1.688 1.784 |
| an edge, 40 x 40 m: the quick arithmetic | 0.910 0.902 0.925 |
| a face, 120 x 4 m: the plan's, the library's cast | 1.620 1.609 1.683 |
| a face, 120 x 4 m: the cut box | 1.617 1.611 1.667 |
| a face, 120 x 4 m: the quick arithmetic | 0.814 0.807 0.819 |

### EN read three ways, with the exact sweep

In joules above the energy at the tick before first touch, the most at any tick (`energy-1.out`, which holds the same
with the plan's sweep): as EN reads it; from the tick after first touch on; and with the speed halfway through each tick.

| Run | W1 | W2 | W2n | W3 |
|---|---|---|---|---|
| E1 0.080 m | +835.2; +835.2; +838.8 | +726.7; +726.7; +726.6 | +94.5; +62.1; +37.5 | +94.5; +62.1; +37.5 |
| E1 0.120 m | +1224.4; +1224.4; +1227.8 | +1120.1; +1120.1; +1119.5 | +128.2; +74.2; +44.4 | +128.2; +74.2; +44.4 |
| E2 0.080 m | +823.0; +823.0; +823.7 | +817.0; +817.0; +821.6 | +187.8; -460.7; -331.4 | +187.8; -460.7; -331.4 |
| E2 0.120 m | +1343.8; +1343.8; +1347.5 | +1309.0; +1309.0; +1312.1 | +629.9; -193.5; +77.4 | +629.9; -193.5; +77.4 |
| E5 45° 2 km/h | +574.1; +574.1; +574.5 | +496.1; +496.1; +495.2 | +46.3; +23.3; +14.9 | +46.3; +23.3; +14.9 |
| E5 45° 15 km/h | +827.6; +827.6; +828.4 | +885.7; +885.7; +889.3 | +153.7; -537.7; -347.3 | +153.7; -537.7; -347.3 |
| E5 30° 2 km/h | +559.6; +559.6; +560.0 | +496.6; +496.6; +495.6 | +49.5; +49.5; +10.2 | +49.5; +49.5; +10.2 |
| E5 30° 15 km/h | +963.4; +963.4; +968.4 | +953.4; +953.4; +950.2 | +190.4; -589.2; -345.8 | +190.4; -589.2; -345.8 |
| F1 | +330.7; +330.7; +331.1 | +564.0; +564.0; +564.3 | +90.6; -392.3; -274.2 | -6.1; -24.3; -15.3 |
