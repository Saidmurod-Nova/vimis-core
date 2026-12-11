uniffi::setup_scaffolding!();

#[derive(Debug, uniffi::Error, thiserror::Error)]
pub enum CoreError {
    #[error("Unit price cannot be negative")]
    NegativePrice,
    #[error("Quantity must be greater than zero")]
    InvalidQuantity,
    #[error("Cart total exceeds the supported range")]
    TotalOverflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum UserRole {
    Buyer,
    Seller,
    Courier,
    Admin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, uniffi::Enum)]
pub enum OrderStatus {
    Pending,
    Accepted,
    Preparing,
    Delivering,
    Completed,
    Cancelled,
}

#[derive(Clone, Debug, uniffi::Record)]
pub struct CartLine {
    pub unit_price: i64,
    pub quantity: u32,
}

#[uniffi::export]
pub fn cart_subtotal(lines: Vec<CartLine>) -> Result<i64, CoreError> {
    lines.into_iter().try_fold(0_i64, |total, line| {
        if line.unit_price < 0 {
            return Err(CoreError::NegativePrice);
        }
        if line.quantity == 0 {
            return Err(CoreError::InvalidQuantity);
        }
        let line_total = line
            .unit_price
            .checked_mul(i64::from(line.quantity))
            .ok_or(CoreError::TotalOverflow)?;
        total
            .checked_add(line_total)
            .ok_or(CoreError::TotalOverflow)
    })
}

#[uniffi::export]
pub fn is_valid_coordinates(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude)
}

#[uniffi::export]
pub fn can_transition_order(from: OrderStatus, to: OrderStatus) -> bool {
    matches!(
        (from, to),
        (
            OrderStatus::Pending,
            OrderStatus::Accepted | OrderStatus::Cancelled
        ) | (
            OrderStatus::Accepted,
            OrderStatus::Preparing | OrderStatus::Cancelled
        ) | (
            OrderStatus::Preparing,
            OrderStatus::Delivering | OrderStatus::Completed | OrderStatus::Cancelled
        ) | (
            OrderStatus::Delivering,
            OrderStatus::Completed | OrderStatus::Cancelled
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtotal_sums_multiple_lines() {
        let lines = vec![
            CartLine {
                unit_price: 125_000,
                quantity: 2,
            },
            CartLine {
                unit_price: 50_000,
                quantity: 1,
            },
        ];
        assert_eq!(cart_subtotal(lines).unwrap(), 300_000);
    }

    #[test]
    fn subtotal_rejects_negative_prices_and_zero_quantity() {
        assert!(matches!(
            cart_subtotal(vec![CartLine {
                unit_price: -1,
                quantity: 1
            }]),
            Err(CoreError::NegativePrice)
        ));
        assert!(matches!(
            cart_subtotal(vec![CartLine {
                unit_price: 1,
                quantity: 0
            }]),
            Err(CoreError::InvalidQuantity)
        ));
    }

    #[test]
    fn subtotal_detects_overflow() {
        assert!(matches!(
            cart_subtotal(vec![CartLine {
                unit_price: i64::MAX,
                quantity: 2
            }]),
            Err(CoreError::TotalOverflow)
        ));
    }

    #[test]
    fn coordinates_are_bounded_and_finite() {
        assert!(is_valid_coordinates(41.3, 69.2));
        assert!(!is_valid_coordinates(91.0, 0.0));
        assert!(!is_valid_coordinates(f64::NAN, 0.0));
    }

    #[test]
    fn order_transitions_reject_terminal_and_skipped_states() {
        assert!(can_transition_order(
            OrderStatus::Pending,
            OrderStatus::Accepted
        ));
        assert!(!can_transition_order(
            OrderStatus::Pending,
            OrderStatus::Completed
        ));
        assert!(!can_transition_order(
            OrderStatus::Completed,
            OrderStatus::Cancelled
        ));
    }
}
