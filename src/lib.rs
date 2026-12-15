pub enum Observation {
    Normal,
    Abnormal,
    ExpectedWait,
    Hold,
    Unknown,
    Failed,
}

pub enum Delivery<'a> {
    Unattempted,
    Ack(&'a str),
    Unknown,
    Failed,
}

pub fn decide(
    verified_source: bool,
    now: u64,
    observed: u64,
    max_age: u64,
    reevaluate_at: u64,
    observation: Observation,
    event_id: Option<&str>,
    delivery: Delivery<'_>,
) -> (&'static str, &'static str) {
    if !verified_source {
        return ("existing", "source");
    }

    match observation {
        Observation::Hold => return ("existing", "hold"),
        Observation::Unknown => return ("existing", "unknown"),
        Observation::Failed => return ("existing", "observation_failed"),
        _ => {}
    }

    if now == 0 || observed == 0 || max_age == 0 || reevaluate_at == 0 || observed > now {
        return ("existing", "clock");
    }

    if now - observed >= max_age {
        return ("existing", "stale");
    }

    if now >= reevaluate_at {
        return ("existing", "reevaluate");
    }

    let ack = match delivery {
        Delivery::Unknown | Delivery::Failed => return ("existing", "delivery_uncertain"),
        Delivery::Unattempted => None,
        Delivery::Ack(value) => Some(value),
    };

    match observation {
        Observation::Normal => {
            if event_id.is_none() {
                ("unchanged", "normal")
            } else {
                ("existing", "event_id")
            }
        }
        Observation::ExpectedWait => {
            let id = match valid_event_id(event_id) {
                Some(id) => id,
                None => return ("existing", "expected_wait_unconfirmed"),
            };

            if ack == Some(id) {
                ("unchanged", "expected_wait")
            } else {
                ("existing", "expected_wait_unconfirmed")
            }
        }
        Observation::Abnormal => {
            let id = match valid_event_id(event_id) {
                Some(id) => id,
                None => return ("existing", "event_id"),
            };

            match ack {
                Some(acked) => {
                    if !valid_ack(acked) {
                        ("existing", "delivery_uncertain")
                    } else if acked == id {
                        ("unchanged", "acknowledged_duplicate")
                    } else {
                        ("candidate", "new_anomaly")
                    }
                }
                None => ("candidate", "new_anomaly"),
            }
        }
        Observation::Hold | Observation::Unknown | Observation::Failed => {
            unreachable!("handled above")
        }
    }
}

fn valid_event_id(event_id: Option<&str>) -> Option<&str> {
    let id = event_id?;
    if id.trim().is_empty() || id.len() > 64 {
        None
    } else {
        Some(id)
    }
}

fn valid_ack(ack: &str) -> bool {
    !ack.trim().is_empty() && ack.len() <= 64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Comparison {
    First,
    Recovered,
    Changed,
    Uncomparable,
    Same,
}

pub fn decide_with_comparison(
    comparison: Comparison,
    verified_source: bool,
    now: u64,
    observed: u64,
    max_age: u64,
    reevaluate_at: u64,
    observation: Observation,
    event_id: Option<&str>,
    delivery: Delivery<'_>,
) -> (&'static str, &'static str) {
    match comparison {
        Comparison::First => ("existing", "first"),
        Comparison::Recovered => ("existing", "recovered"),
        Comparison::Changed => ("existing", "changed"),
        Comparison::Uncomparable => ("existing", "uncomparable"),
        Comparison::Same => decide(
            verified_source,
            now,
            observed,
            max_age,
            reevaluate_at,
            observation,
            event_id,
            delivery,
        ),
    }
}
