use kuon_watch_gate::{decide, decide_with_comparison, Comparison, Delivery, Observation};

#[test]
fn first_poll_and_transitions_cannot_suppress_review() {
    for comparison in [
        Comparison::First,
        Comparison::Recovered,
        Comparison::Changed,
        Comparison::Uncomparable,
    ] {
        let (action, reason) = decide_with_comparison(
            comparison,
            true,
            100,
            99,
            10,
            110,
            Observation::Normal,
            None,
            Delivery::Unattempted,
        );
        assert_eq!(action, "existing");
        assert!(!reason.is_empty());
    }
}

#[test]
fn even_a_matching_ack_does_not_hide_a_severity_change() {
    let (action, _) = decide_with_comparison(
        Comparison::Changed,
        true,
        100,
        99,
        10,
        110,
        Observation::Abnormal,
        Some("incident"),
        Delivery::Ack("incident"),
    );
    assert_eq!(action, "existing");
}

#[test]
fn same_preserves_both_the_decision_and_reason() {
    // Use fresh values because the original public enums need not implement Copy.
    let observations: [fn() -> Observation; 6] = [
        || Observation::Normal,
        || Observation::Abnormal,
        || Observation::ExpectedWait,
        || Observation::Failed,
        || Observation::Hold,
        || Observation::Unknown,
    ];
    let deliveries: [fn() -> Delivery<'static>; 5] = [
        || Delivery::Unattempted,
        || Delivery::Unknown,
        || Delivery::Failed,
        || Delivery::Ack("incident"),
        || Delivery::Ack("other"),
    ];
    for verified in [true, false] {
        for (now, observed, age, due) in [
            (10, 9, 2, 11),
            (10, 8, 2, 11),
            (10, 9, 2, 10),
            (10, 11, 2, 12),
            (u64::MAX, 1, u64::MAX, u64::MAX),
        ] {
            for observation in observations {
                for delivery in deliveries {
                    for id in [None, Some("incident"), Some(" ")] {
                        let base = decide(
                            verified,
                            now,
                            observed,
                            age,
                            due,
                            observation(),
                            id,
                            delivery(),
                        );
                        let guarded = decide_with_comparison(
                            Comparison::Same,
                            verified,
                            now,
                            observed,
                            age,
                            due,
                            observation(),
                            id,
                            delivery(),
                        );
                        assert_eq!(guarded, base);
                    }
                }
            }
        }
    }
}

#[test]
fn prior_ack_cannot_hide_recovery_or_expiration() {
    for (comparison, observed, due) in [
        (Comparison::Recovered, 99, 110),
        (Comparison::Same, 90, 110),
        (Comparison::Same, 99, 100),
    ] {
        let (action, _) = decide_with_comparison(
            comparison,
            true,
            100,
            observed,
            10,
            due,
            Observation::Normal,
            None,
            Delivery::Ack("E"),
        );
        assert_eq!(action, "existing");
    }
    let (action, _) = decide_with_comparison(
        Comparison::Recovered,
        true,
        100,
        99,
        10,
        110,
        Observation::Normal,
        Some("E"),
        Delivery::Ack("E"),
    );
    assert_eq!(action, "existing");
}
