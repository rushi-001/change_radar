use std::error::Error;
use std::fmt::{self, Display, Formatter};

use flume::{Receiver, Sender};

use crate::event::EngineEvent;

#[derive(Clone)]
pub struct EventPublisher {
    sender: Sender<EngineEvent>,
}

pub struct EventSubscriber {
    receiver: Receiver<EngineEvent>,
}

pub fn event_channel() -> (EventPublisher, EventSubscriber) {
    let (sender, receiver) = flume::unbounded();
    (EventPublisher { sender }, EventSubscriber { receiver })
}

impl EventPublisher {
    pub fn publish(&self, event: EngineEvent) -> Result<(), EventChannelClosed> {
        self.sender.send(event).map_err(|_| EventChannelClosed)
    }
}

impl EventSubscriber {
    pub async fn receive(&self) -> Result<EngineEvent, EventChannelClosed> {
        self.receiver
            .recv_async()
            .await
            .map_err(|_| EventChannelClosed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventChannelClosed;

impl Display for EventChannelClosed {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("event channel closed")
    }
}

impl Error for EventChannelClosed {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{IndexPhase, IndexProgress};

    fn sample_event() -> EngineEvent {
        EngineEvent::IndexProgress(IndexProgress {
            phase: IndexPhase::Scanning,
            completed_files: 1,
            total_files: 5,
            current_file: None,
        })
    }

    #[test]
    fn published_event_is_received_in_order() {
        let (publisher, subscriber) = event_channel();
        let first = sample_event();
        let second = EngineEvent::NewFindings(Vec::new());

        publisher.publish(first.clone()).unwrap();
        publisher.publish(second.clone()).unwrap();

        assert_eq!(subscriber.receiver.try_recv().unwrap(), first);
        assert_eq!(subscriber.receiver.try_recv().unwrap(), second);
    }

    #[test]
    fn publishing_after_subscriber_drops_reports_closed_channel() {
        let (publisher, subscriber) = event_channel();
        drop(subscriber);

        assert_eq!(publisher.publish(sample_event()), Err(EventChannelClosed));
    }
}
