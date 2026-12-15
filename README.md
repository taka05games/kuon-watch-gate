# Kuon Watch Gate

A dependency-free Rust function for deciding when a monitoring loop can skip
**optional AI review** of a repeated event. It returns a decision and a reason.
It does no I/O and holds no state.

For example, a worker has already reported a failed job. Another poll finds
the same incident ten seconds later. If the report was acknowledged and the
next review is not due, the caller can avoid asking a model to review it again.
Polling, incident handling and recovery still run.

[日本語の概要](#日本語の概要) · [Decision tests](tests/decisions.rs)

## Try it locally

With a recent stable Rust toolchain, run these commands from the cloned repository.

```sh
cargo test --locked --offline
```

For a local consumer, put the checkout next to your application and add this
entry under `[dependencies]` in the application's `Cargo.toml`.

```toml
kuon-watch-gate = { path = "../kuon-watch-gate" }
```

## One incident across three polls

```rust
use kuon_watch_gate::{decide, Delivery, Observation};

fn main() {
    // Synthetic timestamps in seconds. Recheck the incident at t=1060.
    let poll = |now, observed, delivery| {
        decide(true, now, observed, 60, 1060, Observation::Abnormal,
               Some("job-7:failure-1"), delivery)
    };

    assert_eq!(poll(1000, 995, Delivery::Unattempted),
               ("candidate", "new_anomaly"));
    assert_eq!(poll(1010, 1005, Delivery::Ack("job-7:failure-1")),
               ("unchanged", "acknowledged_duplicate"));
    assert_eq!(poll(1060, 1055, Delivery::Ack("job-7:failure-1")),
               ("existing", "reevaluate"));
}
```

Only the middle poll is eligible to skip optional review. This is a synthetic
example. The library does not measure token usage or predict savings.

## Guarding the first poll and recovery

Use `decide_with_comparison` when the caller tracks previous observations.
Only pass `Comparison::Same` after comparing the source, incident identity,
severity and other material state. This delegates to `decide` with the same
inputs, including the original review deadline. A matching ID alone is
insufficient. With missing history use `First` or `Uncomparable`.

```rust
use kuon_watch_gate::{decide_with_comparison, Comparison, Delivery, Observation};

fn main() {
    let poll = |change| decide_with_comparison(
        change, true, 100, 99, 10, 110, Observation::Normal, None, Delivery::Unattempted,
    );
    assert_eq!(poll(Comparison::First).0, "existing");
    assert_eq!(poll(Comparison::Recovered).0, "existing");
    assert_eq!(poll(Comparison::Same).0, "unchanged");
}
```

[Transition tests](tests/transitions.rs) compare the guarded and original
decisions across delivery states, deadline boundaries and event IDs.

## How to use the decision

| First return value | Caller action |
| --- | --- |
| `candidate` | Run your normal checks for a new incident. Delivery still needs a separate decision. |
| `unchanged` | Consider skipping optional review if the caller also verified there was no transition. |
| `existing` | Keep the normal evaluation path. Reconcile uncertain delivery before any retry. |

The second return value is a reason code. For example, `stale` means the
observation is at least `max_age` old, and `reevaluate` means review is due.
See [the source](src/lib.rs) for precedence and all reason codes.

### Caller responsibilities

- Keep previous state outside this library. Always process the first poll,
  changes in severity and transitions to healthy separately. A fresh
  `Normal` with no event ID can return `unchanged` even after a failure.
  This branch does not validate the contents of an acknowledgement.
- Verify the source and acknowledgement yourself. Use a new ID for a new
  incident or material change. Reuse the same ID only for exact repeats.
  IDs must be nonblank and at most 64 UTF-8 bytes. Matching is exact,
  including spaces. `ExpectedWait` requires an acknowledgement for that ID.
- Use nonzero timestamps in one unit and clock domain, a positive age limit
  and an absolute review deadline. Do not slide the deadline forward on
  every poll. Keep monitoring, alerts and recovery independent of this gate.
- If the delivery result is uncertain, pass `Delivery::Unknown`. Never
  interpret a routing decision as permission to send, retry or restart.

## 日本語の概要

監視ループで、同じ障害をAIに繰り返し確認させる必要があるかを判定するRustライブラリです。
上の例では初回の異常を確認し、受領済みの同一障害は再確認を省く候補にし、
期限が来たら通常の確認に戻します。

前回の状態は呼び出し側で保持してください。`decide_with_comparison` に比較結果を渡すと、同一と確認した場合だけ従来の判定に進みます。初回、深刻度の変化、復旧直後は
必ず通常の処理に通します。監視・通知・復旧処理は判定結果にかかわらず継続してください。

## Feedback and license

For a bug report, include a minimal synthetic input, the actual decision and
the expected result. Please keep real incident data and credentials private.

Developed with AI assistance. Distributed under the [MIT License](LICENSE).
