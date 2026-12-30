mod channel;
mod event;
mod state;

pub use channel::{EventChannelClosed, EventPublisher, EventSubscriber, event_channel};
pub use event::{
    EngineEvent, Finding, FindingSeverity, GraphDelta, GraphEdge, IndexPhase, IndexProgress,
};
pub use state::AppState;

pub const APP_NAME: &str = "Changes Radar";

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_returns_sum_of_inputs() {
        let sum = add(2, 2);
        assert_eq!(sum, 4);
    }
}
