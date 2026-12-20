use app::shift_close::{DenominationCount, Reconciliation, ReconciliationError, can_access_shift};

fn count(denomination: i64, quantity: i64) -> DenominationCount {
    DenominationCount { denomination, quantity }
}

#[test]
fn cash_reconciliation_uses_opening_plus_signed_cash_net() {
    let result = Reconciliation::calculate(
        1_000,
        [350, -50, 200],
        vec![count(1_000, 1), count(500, 1), count(1, 0)],
        None,
    )
    .unwrap();
    assert_eq!(result.opening_cash, 1_000);
    assert_eq!(result.cash_net, 500);
    assert_eq!(result.expected_cash, 1_500);
    assert_eq!(result.counted_cash, 1_500);
    assert_eq!(result.difference, 0);
    assert_eq!(result.difference_reason, None);
    assert_eq!(result.counts.len(), 3);
}

#[test]
fn empty_shift_and_empty_cash_drawer_reconcile_to_zero() {
    let result = Reconciliation::calculate(0, [], vec![], None).unwrap();
    assert_eq!(result.cash_net, 0);
    assert_eq!(result.expected_cash, 0);
    assert_eq!(result.counted_cash, 0);
    assert_eq!(result.difference, 0);
}

#[test]
fn shortage_and_overage_require_a_nonblank_reason() {
    for counts in [vec![], vec![count(100, 2)]] {
        for reason in [None, Some(String::new()), Some(" \n\t　".to_owned())] {
            assert_eq!(
                Reconciliation::calculate(100, [], counts.clone(), reason),
                Err(ReconciliationError::MissingDifferenceReason)
            );
        }
    }
}

#[test]
fn difference_with_reason_has_no_business_threshold() {
    for (opening, counts, expected_difference) in [
        (100, vec![], -100),
        (100, vec![count(100, 2)], 100),
        (0, vec![count(i64::MAX, 1)], i64::MAX),
    ] {
        let result = Reconciliation::calculate(opening, [], counts, Some("  現金待查  ".to_owned())).unwrap();
        assert_eq!(result.difference, expected_difference);
        assert_eq!(result.difference_reason.as_deref(), Some("現金待查"));
    }
}

#[test]
fn zero_difference_does_not_require_or_invent_a_reason() {
    let result = Reconciliation::calculate(0, [], vec![], Some("　 ".to_owned())).unwrap();
    assert_eq!(result.difference_reason, None);
}

#[test]
fn invalid_count_inputs_are_rejected() {
    for (counts, error) in [
        (vec![count(0, 1)], ReconciliationError::InvalidDenomination),
        (vec![count(-1, 1)], ReconciliationError::InvalidDenomination),
        (vec![count(1, -1)], ReconciliationError::NegativeQuantity),
        (
            vec![count(100, 0), count(100, 1)],
            ReconciliationError::DuplicateDenomination,
        ),
    ] {
        assert_eq!(Reconciliation::calculate(0, [], counts, None), Err(error));
    }
    assert_eq!(
        Reconciliation::calculate(-1, [], vec![], None),
        Err(ReconciliationError::NegativeOpeningCash)
    );
}

#[test]
fn all_monetary_operations_reject_overflow() {
    for (opening, transactions, counts) in [
        (0, vec![i64::MAX, 1], vec![]),
        (0, vec![i64::MIN, -1], vec![]),
        (1, vec![i64::MAX], vec![]),
        (0, vec![], vec![count(i64::MAX, 2)]),
        (0, vec![], vec![count(i64::MAX, 1), count(1, 1)]),
        (0, vec![i64::MIN], vec![]),
    ] {
        assert_eq!(
            Reconciliation::calculate(opening, transactions, counts, Some("待查".to_owned())),
            Err(ReconciliationError::AmountOverflow)
        );
    }
}

#[test]
fn cash_net_does_not_depend_on_transaction_order() {
    for transactions in [vec![i64::MAX, 1, -1], vec![1, -1, i64::MAX], vec![-1, i64::MAX, 1]] {
        let result = Reconciliation::calculate(0, transactions, vec![count(i64::MAX, 1)], None).unwrap();
        assert_eq!(result.cash_net, i64::MAX);
        assert_eq!(result.difference, 0);
    }
}

#[test]
fn integer_json_input_rejects_floats_strings_and_out_of_range_values() {
    for input in [
        r#"{"denomination":1.5,"quantity":1}"#,
        r#"{"denomination":1,"quantity":0.5}"#,
        r#"{"denomination":"100","quantity":1}"#,
        r#"{"denomination":100,"quantity":"1"}"#,
        r#"{"denomination":9223372036854775808,"quantity":1}"#,
        r#"{"denomination":1,"quantity":9223372036854775808}"#,
        r#"{"denomination":1}"#,
        r#"{"quantity":1}"#,
    ] {
        assert!(serde_json::from_str::<DenominationCount>(input).is_err(), "{input}");
    }
}

#[test]
fn cashier_can_only_access_own_shift_and_manager_can_access_all() {
    assert!(can_access_shift(1, "cashier", 1));
    assert!(!can_access_shift(1, "cashier", 2));
    assert!(can_access_shift(1, "manager", 1));
    assert!(can_access_shift(1, "manager", 2));
    for role in ["", "owner", "MANAGER"] {
        assert!(!can_access_shift(1, role, 1));
        assert!(!can_access_shift(1, role, 2));
    }
}
