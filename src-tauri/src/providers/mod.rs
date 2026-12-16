pub mod chatgpt;
pub mod claude;
pub mod deepseek;
pub mod gemini;

use crate::models::{ConnectionStatus, SubscriptionProviderData};

/// Helper: when a live fetch fails transiently, preserve the last known snapshot's metrics
/// marked as `stale = true`, while updating status/error cleanly so no data is lost.
pub fn fallback_with_snapshot(
    mut fresh_error: SubscriptionProviderData,
    cached: Option<SubscriptionProviderData>,
) -> SubscriptionProviderData {
    if let Some(prev) = cached {
        let had_data = prev.primary_window.as_ref().is_some_and(|w| w.available)
            || prev.weekly_window.as_ref().is_some_and(|w| w.available);
        if had_data
            && matches!(
                fresh_error.status,
                ConnectionStatus::Unavailable | ConnectionStatus::Error
            )
        {
            fresh_error.primary_window = prev.primary_window;
            fresh_error.weekly_window = prev.weekly_window;
            fresh_error.extra_windows = prev.extra_windows;
            fresh_error.breakdown = prev.breakdown;
            fresh_error.plan_label = fresh_error.plan_label.or(prev.plan_label);
            fresh_error.last_updated = prev.last_updated;
            fresh_error.stale = true;
        }
    }
    fresh_error
}
