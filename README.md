# lau-fuzzy-logic

**Fuzzy logic and fuzzy systems — reasoning under uncertainty with degrees of truth.**

A Rust library implementing fuzzy set theory, t-norm/t-conorm operations, linguistic variables with hedges, IF-THEN rule bases, Mamdani and Sugeno inference engines, defuzzification methods, and agent decision-making under uncertainty.

---

## What This Does

Provides nine modules that cover the full fuzzy logic pipeline:

| Module | What It Provides |
|---|---|
| `membership` | Triangular, trapezoidal, Gaussian, sigmoid membership functions |
| `operations` | T-norms (min, product, Łukasiewicz, drastic, Hamacher), t-conorms, complements |
| `relations` | Fuzzy relation matrices with max-min and t-norm composition |
| `linguistic` | Linguistic variables with hedges (very, somewhat, not, very very, indeed) |
| `rules` | Fuzzy IF-THEN rules with multi-antecedent firing |
| `inference` | Mamdani and Sugeno inference engines |
| `defuzzification` | Centroid, mean of maxima, bisector, weighted average, LoM, SoM |
| `control` | Complete fuzzy control system: inputs → rules → inference → defuzzification → output |
| `agent` | Fuzzy decision engine, action ranking, confidence levels, belief combination |

All types derive `Serialize`/`Deserialize`. Every module is usable independently or composed into a full pipeline.

---

## Key Idea

Classical logic is binary — true or false. Fuzzy logic lets truth be a degree in [0, 1]. A room isn't just "hot" or "cold"; it's 0.7 hot and 0.3 comfortable. This lets you reason about real-world concepts using linguistic rules ("if temperature is hot then fan speed is high") and get precise numerical outputs.

---

## Install

```toml
[dependencies]
lau-fuzzy-logic = "0.1"
```

Or:

```sh
cargo add lau-fuzzy-logic
```

Dependencies: `serde` (with derive) and `nalgebra` (with serde). Rust 2021 edition.

---

## Quick Start

```rust
use lau_fuzzy_logic::*;
use std::collections::HashMap;

// ── Membership Functions ──
let cold = FuzzySet::triangular("cold", 0.0, 0.0, 30.0, (0.0, 100.0));
let warm = FuzzySet::triangular("warm", 15.0, 35.0, 55.0, (0.0, 100.0));
let hot  = FuzzySet::triangular("hot",  45.0, 70.0, 100.0, (0.0, 100.0));

println!("cold(10) = {}", cold.membership(10.0)); // ≈ 0.67
println!("warm(35) = {}", warm.membership(35.0)); // 1.0

// ── Fuzzy Operations ──
let a = 0.6;
let b = 0.4;
println!("min(0.6, 0.4) = {}", TNorm::Minimum.apply(a, b));  // 0.4
println!("a·b = {}", TNorm::Product.apply(a, b));              // 0.24
println!("complement(0.6) = {}", complement(a));                // 0.4

// ── Linguistic Variables & Hedges ──
let mut temp = LinguisticVariable::new("temperature", (0.0, 100.0));
temp.add_term(FuzzySet::triangular("warm", 15.0, 35.0, 55.0, (0.0, 100.0)));
let very_warm = temp.evaluate("warm", &[Hedge::Very], 25.0).unwrap();
println!("very warm at 25°: {}", very_warm);

// ── Complete Fuzzy Control System ──
let mut temperature = LinguisticVariable::new("temperature", (0.0, 100.0));
temperature.add_term(FuzzySet::triangular("cold", 0.0, 0.0, 30.0, (0.0, 100.0)));
temperature.add_term(FuzzySet::triangular("comfortable", 20.0, 40.0, 60.0, (0.0, 100.0)));
temperature.add_term(FuzzySet::triangular("hot", 50.0, 80.0, 100.0, (0.0, 100.0)));

let mut fan_speed = LinguisticVariable::new("fan_speed", (0.0, 100.0));
fan_speed.add_term(FuzzySet::triangular("off", 0.0, 0.0, 30.0, (0.0, 100.0)));
fan_speed.add_term(FuzzySet::triangular("medium", 20.0, 50.0, 80.0, (0.0, 100.0)));
fan_speed.add_term(FuzzySet::triangular("high", 60.0, 80.0, 100.0, (0.0, 100.0)));

let rules = RuleBase::new(vec![
    FuzzyRule::new(vec![Condition::new("temperature", "cold")], "fan_speed", "off"),
    FuzzyRule::new(vec![Condition::new("temperature", "comfortable")], "fan_speed", "medium"),
    FuzzyRule::new(vec![Condition::new("temperature", "hot")], "fan_speed", "high"),
]);

let ctrl = FuzzyControlSystem::new(
    vec![temperature], fan_speed, rules,
    TNorm::Minimum, DefuzzificationMethod::Centroid, 200,
);

let mut inputs = HashMap::new();
inputs.insert("temperature".into(), 25.0);
println!("Fan speed at 25°C: {}", ctrl.compute(&inputs)); // low

inputs.insert("temperature".into(), 90.0);
println!("Fan speed at 90°C: {}", ctrl.compute(&inputs)); // high

// ── Agent Decision Engine ──
let speed_crit = Criterion::new("speed", 0.4,
    FuzzySet::new("speed_fav", MembershipShape::Trapezoidal { a: 0.0, b: 0.5, c: 1.0, d: 1.0 }, (0.0, 1.0)));
let rel_crit = Criterion::new("reliability", 0.6,
    FuzzySet::new("rel_fav", MembershipShape::Sigmoid { a: 10.0, c: 0.5 }, (0.0, 1.0)));

let engine = FuzzyDecisionEngine::new(vec![speed_crit, rel_crit], TNorm::Product);
let actions = vec![
    Action::new("fast_risky").with_score("speed", 0.9).with_score("reliability", 0.3),
    Action::new("slow_reliable").with_score("speed", 0.2).with_score("reliability", 0.9),
    Action::new("balanced").with_score("speed", 0.6).with_score("reliability", 0.6),
];
let best = engine.best_action(&actions);
println!("Best action: {:?}", best);
```

---

## API Reference

### `membership` — Fuzzy Sets & Membership Functions

#### `MembershipShape` enum

| Variant | Parameters | Shape |
|---|---|---|
| `Triangular { a, b, c }` | left, peak, right | Triangle peaking at b |
| `Trapezoidal { a, b, c, d }` | left, rise, fall, right | Flat top between b and c |
| `Gaussian { mean, sigma }` | center, spread | Bell curve |
| `Sigmoid { a, c }` | slope, midpoint | S-curve, 0.5 at c |

#### `FuzzySet`

| Method | Description |
|---|---|
| `new(name, shape, domain)` | Constructor |
| `triangular(name, a, b, c, domain)` | Convenience constructor |
| `trapezoidal(name, a, b, c, d, domain)` | Convenience constructor |
| `gaussian(name, mean, sigma, domain)` | Convenience constructor |
| `sigmoid(name, a, c, domain)` | Convenience constructor |
| `membership(x) → f64` | Evaluate degree of membership at x |
| `sample(n) → Vec<(f64, f64)>` | n+1 equally-spaced (x, μ) samples |

### `operations` — T-Norms, T-Conorms, Complements

#### `TNorm` enum

| Variant | Formula |
|---|---|
| `Minimum` | min(a, b) |
| `Product` | a × b |
| `Łukasiewicz { p }` | max(a + b − 1, 0) |
| `Drastic` | b if a=1, a if b=1, else 0 |
| `Hamacher { gamma }` | ab / (γ + (1−γ)(a+b−ab)) |

#### `TConorm` enum

| Variant | Formula |
|---|---|
| `Maximum` | max(a, b) |
| `ProbabilisticSum` | a + b − ab |
| `BoundedSum` | min(a + b, 1) |
| `Drastic` | b if a=0, a if b=0, else 1 |
| `EinsteinSum` | (a + b) / (1 + ab) |

#### Complement functions

| Function | Formula |
|---|---|
| `complement(a)` | 1 − a |
| `yager_complement(a, w)` | (1 − aʷ)^(1/w) |
| `sugeno_complement(a, λ)` | (1 − a) / (1 + λa) |

### `relations` — Fuzzy Relations

#### `FuzzyRelation`

| Method | Description |
|---|---|
| `new(row_labels, col_labels, data)` | Create from flat row-major data |
| `get(i, j) → f64` | Membership at (i, j) |
| `compose_max_min(other)` | Max-min composition |
| `compose_tnorm(other, tnorm)` | Generalized t-norm composition |
| `transpose()` | Transpose relation |
| `is_reflexive(tolerance)` | Diagonal all 1.0 |
| `is_symmetric(tolerance)` | Matrix equals its transpose |

### `linguistic` — Linguistic Variables & Hedges

#### `Hedge` enum

| Variant | Effect |
|---|---|
| `Very` | μ² — concentrates membership |
| `Somewhat` | √μ — dilates membership |
| `Not` | 1 − μ — negation |
| `VeryVery` | μ⁴ — strong concentration |
| `Indeed` | 2μ² if μ≥0.5, else 1−2(1−μ)² |

#### `LinguisticVariable`

| Method | Description |
|---|---|
| `new(name, domain)` | Create empty variable |
| `add_term(fuzzy_set)` | Add a fuzzy set term |
| `term(name) → Option<&FuzzySet>` | Look up by name |
| `evaluate(term_name, hedges, x) → Option<f64>` | Evaluate with hedges |

### `rules` — Fuzzy IF-THEN Rules

#### `FuzzyRule`

| Method | Description |
|---|---|
| `new(antecedents, consequent_var, consequent_term)` | Constructor |
| `with_weight(w)` | Set rule weight |
| `fire(memberships, tnorm) → f64` | Compute firing strength |

#### `RuleBase`

| Method | Description |
|---|---|
| `new(rules)` | Constructor |
| `fire_all(membership_fn, tnorm)` | Fire all rules with a membership lookup function |

### `inference` — Mamdani & Sugeno

#### `MamdaniInference`

| Method | Description |
|---|---|
| `new(inputs, output, rules, tnorm)` | Constructor |
| `infer(inputs, sample_count) → InferenceResult` | Run inference, returns aggregated output shape |

#### `SugenoInference`

| Method | Description |
|---|---|
| `new(inputs, rules, outputs, tnorm)` | Constructor |
| `infer(inputs, input_order) → InferenceResult` | Weighted average output |

#### `SugenoOutput` enum

| Variant | Description |
|---|---|
| `Constant(c)` | Fixed output per rule |
| `Linear { coefficients, constant }` | z = a₁x₁ + a₂x₂ + … + b |

### `defuzzification`

| Function | Description |
|---|---|
| `centroid(samples)` | Weighted average of x by μ |
| `mean_of_maxima(samples)` | Average x where μ is maximum |
| `bisector(samples)` | Point splitting area in half |
| `weighted_average(items)` | For Sugeno-style (value, weight) pairs |
| `largest_of_max(samples)` | Rightmost x with maximum μ |
| `smallest_of_max(samples)` | Leftmost x with maximum μ |

### `control` — Fuzzy Control System

#### `DefuzzificationMethod`

`Centroid`, `MeanOfMaxima`, `Bisector`.

#### `FuzzyControlSystem`

| Method | Description |
|---|---|
| `new(inputs, output, rules, tnorm, defuzz, samples)` | Full pipeline constructor |
| `compute(inputs) → f64` | Crisp input → crisp output |
| `get_aggregated(inputs)` | Aggregated output shape for visualization |
| `get_firing_strengths(inputs)` | Per-rule firing strengths |

### `agent` — Fuzzy Agent Reasoning

#### `FuzzyDecisionEngine`

| Method | Description |
|---|---|
| `new(criteria, tnorm)` | Weighted criteria constructor |
| `evaluate_action(action) → f64` | Overall favorability [0, 1] |
| `rank_actions(actions)` | Sort by fuzzy score (best first) |
| `best_action(actions)` | Top-ranked action with score |

#### `Confidence` enum

`VeryLow` (0.1), `Low` (0.3), `Medium` (0.5), `High` (0.7), `VeryHigh` (0.9). Convertible to/from f64.

#### `FuzzyBelief`

| Method | Description |
|---|---|
| `new(proposition, truth_value, confidence)` | Create a belief |
| `combine(other)` | Confidence-weighted averaging |

---

## How It Works

### The Fuzzy Pipeline

1. **Fuzzification**: Crisp inputs → membership degrees via `FuzzySet::membership()`
2. **Rule evaluation**: Antecedent memberships combined via t-norm → firing strength
3. **Implication**: Firing strength clips/modifies the consequent fuzzy set
4. **Aggregation**: All implicated consequents combined via max
5. **Defuzzification**: Aggregated fuzzy set → single crisp number

### T-Norms and T-Conorms

T-norms generalize logical AND; t-conorms generalize logical OR. Different t-norms produce different behaviors:
- **Minimum**: conservative (Zadeh's original)
- **Product**: smooth, differentiable
- **Łukasiewicz**: allows compensation

De Morgan's laws hold: `complement(tnorm(a,b)) == tconorm(complement(a), complement(b))`.

### Mamdani vs Sugeno

**Mamdani**: Output is a fuzzy set, defuzzified to get a crisp value. Good for linguistic interpretability.

**Sugeno**: Output is a function (constant or linear), crisp output via weighted average. Computationally efficient, easier to optimize.

### Linguistic Hedges

Hedges modify membership functions to express intensity:
- "very warm" = μ(warm)² — narrows the set
- "somewhat warm" = √μ(warm) — widens the set
- "not warm" = 1 − μ(warm) — negates

### Fuzzy Decision Engine

Each action is scored across weighted criteria. The criterion's membership function maps raw scores to favorability degrees. The weighted average produces a single [0, 1] score per action. Actions are then ranked or the best selected.

---

## The Math

### Membership Functions

- **Triangular**: μ(x) = max(0, min((x−a)/(b−a), (c−x)/(c−b)))
- **Trapezoidal**: μ(x) = max(0, min((x−a)/(b−a), 1, (d−x)/(d−c)))
- **Gaussian**: μ(x) = exp(−(x−μ)² / 2σ²)
- **Sigmoid**: μ(x) = 1 / (1 + exp(−a(x−c)))

### T-Norm Axioms

A valid t-norm T(a, b) satisfies: commutativity, associativity, monotonicity, and T(a, 1) = a.

### Max-Min Composition

For relations R (n×m) and S (m×p): (R ∘ S)[i,j] = max_k min(R[i,k], S[k,j])

### Centroid Defuzzification

x* = Σ(xᵢ · μ(xᵢ)) / Σ μ(xᵢ)

### Sugeno Weighted Average

z* = Σ(wᵢ · zᵢ) / Σ wᵢ, where wᵢ is the firing strength of rule i and zᵢ is its output function evaluated at the inputs.

### Belief Combination

combined_truth = (μ₁·c₁ + μ₂·c₂) / (c₁ + c₂), where μ is truth value and c is confidence.

---

## Testing

63 tests covering:

- Membership function shapes: triangular peaks, trapezoidal plateaus, Gaussian bells, sigmoid transitions
- T-norm/t-conorm correctness and De Morgan's law verification
- Fuzzy relation composition, reflexivity, symmetry, transpose
- Hedge application (very, somewhat, not, very very, indeed)
- Rule firing with single/multi antecedents, weighted rules, empty antecedents
- Mamdani inference with hot/cold/overlap inputs
- Sugeno inference with constant and linear outputs
- Defuzzification: symmetric centroid, plateau mean-of-maxima, bisector, LoM/SoM
- Fuzzy control system: cold→low fan, hot→high fan, comfortable→medium, monotonicity
- Agent decision: action evaluation, ranking, best selection, confidence, belief combination

Run them:

```sh
cargo test
```

---

## License

MIT
