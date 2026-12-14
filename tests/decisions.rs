use kuon_watch_gate::{decide, Delivery, Observation};

#[test]
fn normal() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("unchanged", "normal"));
}

#[test]
fn new_anomaly() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        Some("test-A"),
        Delivery::Unattempted,
    );
    assert_eq!(result, ("candidate", "new_anomaly"));
}

#[test]
fn duplicate_ack() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        Some("test-A"),
        Delivery::Ack("test-A"),
    );
    assert_eq!(result, ("unchanged", "acknowledged_duplicate"));
}

#[test]
fn different_ack() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        Some("test-B"),
        Delivery::Ack("test-A"),
    );
    assert_eq!(result, ("candidate", "new_anomaly"));
}

#[test]
fn sent_unknown() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        Some("test-A"),
        Delivery::Unknown,
    );
    assert_eq!(result, ("existing", "delivery_uncertain"));
}

#[test]
fn send_failed() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Normal,
        None,
        Delivery::Failed,
    );
    assert_eq!(result, ("existing", "delivery_uncertain"));
}

#[test]
fn bad_ack() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        Some("test-A"),
        Delivery::Ack(""),
    );
    assert_eq!(result, ("existing", "delivery_uncertain"));
}

#[test]
fn source() {
    let result = decide(
        false,
        1000,
        990,
        60,
        1060,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "source"));
}

#[test]
fn hold_even_with_ack() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Hold,
        Some("test-A"),
        Delivery::Ack("test-A"),
    );
    assert_eq!(result, ("existing", "hold"));
}

#[test]
fn state_unknown() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Unknown,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "unknown"));
}

#[test]
fn observation_failed() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Failed,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "observation_failed"));
}

#[test]
fn future() {
    let result = decide(
        true,
        1000,
        1001,
        60,
        1060,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "clock"));
}

#[test]
fn invalid_limit() {
    let result = decide(
        true,
        1000,
        990,
        0,
        1060,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "clock"));
}

#[test]
fn fresh_boundary_minus_1() {
    let result = decide(
        true,
        1000,
        941,
        60,
        1060,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("unchanged", "normal"));
}

#[test]
fn stale_equality() {
    let result = decide(
        true,
        1000,
        940,
        60,
        1060,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "stale"));
}

#[test]
fn deadline() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1000,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "reevaluate"));
}

#[test]
fn deadline_wins_over_ack() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1000,
        Observation::Abnormal,
        Some("test-A"),
        Delivery::Ack("test-A"),
    );
    assert_eq!(result, ("existing", "reevaluate"));
}

#[test]
fn missing_anomaly_id() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "event_id"));
}

#[test]
fn contradictory_normal_id() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Normal,
        Some("test-A"),
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "event_id"));
}

#[test]
fn invalid_event_id() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        Some("  "),
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "event_id"));
}

#[test]
fn oversize_event_id() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::Abnormal,
        Some("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"),
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "event_id"));
}

#[test]
fn future_extreme() {
    let result = decide(
        true,
        1000,
        u64::MAX,
        60,
        1060,
        Observation::Normal,
        None,
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "clock"));
}

#[test]
fn expected_wait() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::ExpectedWait,
        Some("test-W"),
        Delivery::Ack("test-W"),
    );
    assert_eq!(result, ("unchanged", "expected_wait"));
}

#[test]
fn expected_wait_unreported() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::ExpectedWait,
        Some("test-W"),
        Delivery::Unattempted,
    );
    assert_eq!(result, ("existing", "expected_wait_unconfirmed"));
}

#[test]
fn expected_wait_other_incident() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1060,
        Observation::ExpectedWait,
        Some("test-W"),
        Delivery::Ack("test-OLD"),
    );
    assert_eq!(result, ("existing", "expected_wait_unconfirmed"));
}

#[test]
fn expected_wait_deadline() {
    let result = decide(
        true,
        1000,
        990,
        60,
        1000,
        Observation::ExpectedWait,
        Some("test-W"),
        Delivery::Ack("test-W"),
    );
    assert_eq!(result, ("existing", "reevaluate"));
}

#[test]
fn expected_wait_stale() {
    let result = decide(
        true,
        1000,
        940,
        60,
        1060,
        Observation::ExpectedWait,
        Some("test-W"),
        Delivery::Ack("test-W"),
    );
    assert_eq!(result, ("existing", "stale"));
}

#[test]
fn untrimmed_ids_do_not_deduplicate() {
    assert_eq!(
        decide(
            true,
            1000,
            990,
            60,
            1060,
            Observation::Abnormal,
            Some(" event-a"),
            Delivery::Ack("event-a")
        ),
        ("candidate", "new_anomaly")
    );
}
#[test]
fn raw_id_over_64_bytes_is_rejected() {
    let id = format!(" {}", "x".repeat(64));
    assert_eq!(
        decide(
            true,
            1000,
            990,
            60,
            1060,
            Observation::Abnormal,
            Some(&id),
            Delivery::Unattempted
        ),
        ("existing", "event_id")
    );
}
#[test]
fn raw_ack_over_64_bytes_is_uncertain() {
    let ack = format!(" {}", "x".repeat(64));
    assert_eq!(
        decide(
            true,
            1000,
            990,
            60,
            1060,
            Observation::Abnormal,
            Some("event-a"),
            Delivery::Ack(&ack)
        ),
        ("existing", "delivery_uncertain")
    );
}

#[test]
fn expected_wait_needs_exact_ack() {
    assert_eq!(
        decide(
            true,
            1000,
            990,
            60,
            1060,
            Observation::ExpectedWait,
            Some(" event-A "),
            Delivery::Ack("event-A")
        ),
        ("existing", "expected_wait_unconfirmed")
    );
}
#[test]
fn expected_wait_counts_raw_id_bytes() {
    let id = format!("{}event-A", " ".repeat(65));
    assert_eq!(
        decide(
            true,
            1000,
            990,
            60,
            1060,
            Observation::ExpectedWait,
            Some(&id),
            Delivery::Ack(&id)
        ),
        ("existing", "expected_wait_unconfirmed")
    );
}
