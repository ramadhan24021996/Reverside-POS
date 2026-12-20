use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

/// Validate legal order status transitions (separate from payment status).
pub fn can_transition_order(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("DRAFT", "SUBMITTED")
            | ("DRAFT", "CANCELLED")
            | ("SUBMITTED", "CONFIRMED")
            | ("SUBMITTED", "IN_PREPARATION")
            | ("SUBMITTED", "READY")
            | ("SUBMITTED", "CANCELLED")
            | ("SUBMITTED", "REJECTED")
            | ("CONFIRMED", "IN_PREPARATION")
            | ("CONFIRMED", "READY")
            | ("CONFIRMED", "CANCELLED")
            | ("IN_PREPARATION", "READY")
            | ("IN_PREPARATION", "CANCELLED")
            | ("READY", "SERVED")
            | ("READY", "COMPLETED")
            | ("SERVED", "COMPLETED")
            | ("COMPLETED", "COMPLETED")
    )
}

/// Validate legal preparation item transitions (KDS / BDS).
pub fn can_transition_prep_item(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("QUEUED", "ACCEPTED")
            | ("QUEUED", "PREPARING")
            | ("QUEUED", "CANCELLED")
            | ("ACCEPTED", "PREPARING")
            | ("ACCEPTED", "READY")
            | ("ACCEPTED", "CANCELLED")
            | ("PREPARING", "READY")
            | ("PREPARING", "CANCELLED")
            | ("READY", "SERVED")
    )
}

/// Calculate cashier shift expected cash using PRD §7.11 formula:
/// opening_float + cash_sales + cash_in - cash_out - cash_refunds
pub fn calculate_expected_cash(
    opening_float: Decimal,
    cash_sales: Decimal,
    cash_in: Decimal,
    cash_out: Decimal,
    cash_refunds: Decimal,
) -> Decimal {
    opening_float + cash_sales + cash_in - cash_out - cash_refunds
}

/// Convert quantity between units within the same dimension (e.g. kg <-> g, l <-> ml).
pub fn convert_unit_quantity(
    quantity: Decimal,
    from_dimension: &str,
    from_factor: Decimal,
    to_dimension: &str,
    to_factor: Decimal,
) -> Option<Decimal> {
    if from_dimension != to_dimension || to_factor <= dec!(0) {
        return None;
    }
    Some((quantity * from_factor / to_factor).round_dp(4))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TotalsBreakdown {
    pub subtotal: Decimal,
    pub discount_amount: Decimal,
    pub loyalty_discount_amount: Decimal,
    pub service_charge_amount: Decimal,
    pub tax_amount: Decimal,
    pub total_amount: Decimal,
}

/// Server-authoritative totals calculation (PRD §7.6 / §9.2):
/// taxable_base = max(subtotal - discount_amount - loyalty_discount_amount, 0)
/// service_charge = taxable_base * service_rate (if enabled)
/// tax = (taxable_base + service_charge) * tax_rate (if enabled)
/// total = taxable_base + service_charge + tax
pub fn calculate_order_totals(
    subtotal: Decimal,
    discount_amount: Decimal,
    loyalty_discount_amount: Decimal,
    service_charge_rate: Decimal,
    tax_rate: Decimal,
) -> TotalsBreakdown {
    let raw_base = subtotal - discount_amount - loyalty_discount_amount;
    let base = if raw_base < dec!(0) { dec!(0) } else { raw_base };
    let service = (base * service_charge_rate).round_dp(0);
    let tax = ((base + service) * tax_rate).round_dp(0);
    let total = base + service + tax;
    TotalsBreakdown {
        subtotal: subtotal.round_dp(2),
        discount_amount: discount_amount.round_dp(2),
        loyalty_discount_amount: loyalty_discount_amount.round_dp(2),
        service_charge_amount: service.round_dp(2),
        tax_amount: tax.round_dp(2),
        total_amount: total.round_dp(2),
    }
}

/// Calculate earned loyalty points (integer floor).
pub fn calculate_earned_points(net_amount: Decimal, amount_per_point: Decimal) -> i32 {
    if amount_per_point <= dec!(0) || net_amount <= dec!(0) {
        return 0;
    }
    let pts = (net_amount / amount_per_point).floor();
    pts.to_string().parse::<i32>().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_totals_with_tax_and_service() {
        let t = calculate_order_totals(dec!(100000), dec!(10000), dec!(0), dec!(0.05), dec!(0.11));
        assert_eq!(t.subtotal, dec!(100000));
        assert_eq!(t.service_charge_amount, dec!(4500));
        assert_eq!(t.tax_amount, dec!(10395)); // 11% of 94500
        assert_eq!(t.total_amount, dec!(104895));
    }

    #[test]
    fn test_order_totals_zero_tax() {
        let t = calculate_order_totals(dec!(50000), dec!(0), dec!(5000), dec!(0), dec!(0));
        assert_eq!(t.total_amount, dec!(45000));
    }

    #[test]
    fn test_order_state_machine() {
        assert!(can_transition_order("DRAFT", "SUBMITTED"));
        assert!(can_transition_order("IN_PREPARATION", "READY"));
        assert!(!can_transition_order("CANCELLED", "READY"));
        assert!(!can_transition_order("DRAFT", "COMPLETED"));
    }

    #[test]
    fn test_prep_item_state_machine() {
        assert!(can_transition_prep_item("QUEUED", "PREPARING"));
        assert!(can_transition_prep_item("PREPARING", "READY"));
        assert!(!can_transition_prep_item("SERVED", "QUEUED"));
    }

    #[test]
    fn test_cash_reconciliation() {
        let expected = calculate_expected_cash(
            dec!(500000),
            dec!(1250000),
            dec!(100000),
            dec!(50000),
            dec!(25000),
        );
        assert_eq!(expected, dec!(1775000));
    }

    #[test]
    fn test_unit_conversion() {
        assert_eq!(convert_unit_quantity(dec!(1.5), "MASS", dec!(1000), "MASS", dec!(1)), Some(dec!(1500.0000)));
        assert_eq!(convert_unit_quantity(dec!(250), "VOLUME", dec!(1), "VOLUME", dec!(1000)), Some(dec!(0.2500)));
        assert_eq!(convert_unit_quantity(dec!(10), "MASS", dec!(1), "VOLUME", dec!(1)), None);
    }

    #[test]
    fn test_loyalty_points() {
        assert_eq!(calculate_earned_points(dec!(95000), dec!(10000)), 9);
        assert_eq!(calculate_earned_points(dec!(5000), dec!(10000)), 0);
    }
}
