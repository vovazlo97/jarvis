//! Integration tests: mock Fast Path pipeline via Event Bus.
//!
//! Simulates the 5-event Fast Path sequence without any hardware:
//!   WakeWordDetected → Listening → SpeechRecognized → CommandRecognized → CommandExecuted
//!
//! Requires the `jarvis_app` feature (tokio + event_bus).
//! Excluded from Linux CI which runs --no-default-features.

#![cfg(feature = "jarvis_app")]

use jarvis_core::event_bus::JarvisEvent;
use jarvis_core::state::AssistantState;
use std::time::Duration;
use tokio::sync::broadcast;

const CHAN_CAP: usize = 64;

// ── TASK-051: integration test 3 — Event Bus pipeline ordering ───────────────

/// The full 5-event Fast Path sequence must be delivered in order to a subscriber.
#[tokio::test]
async fn test_mock_pipeline_events_arrive_in_order() {
    let (tx, mut rx) = broadcast::channel::<JarvisEvent>(CHAN_CAP);

    let pipeline_events = vec![
        JarvisEvent::WakeWordDetected,
        JarvisEvent::Listening,
        JarvisEvent::SpeechRecognized {
            text: "open browser".to_string(),
        },
        JarvisEvent::CommandRecognized {
            id: "open_browser".to_string(),
            utterance: "open browser".to_string(),
        },
        JarvisEvent::CommandExecuted {
            id: "open_browser".to_string(),
            success: true,
        },
    ];

    for event in &pipeline_events {
        tx.send(event.clone()).expect("send must succeed");
    }

    for expected in &pipeline_events {
        let received = tokio::time::timeout(Duration::from_millis(100), rx.recv())
            .await
            .expect("recv must not time out")
            .expect("recv must not fail");

        assert!(
            std::mem::discriminant(&received) == std::mem::discriminant(expected),
            "expected {:?}, got {:?}",
            expected,
            received
        );
    }
}

/// Multiple subscribers must each receive all pipeline events independently.
#[tokio::test]
async fn test_mock_pipeline_two_subscribers_each_receive_all_events() {
    let (tx, mut rx1) = broadcast::channel::<JarvisEvent>(CHAN_CAP);
    let mut rx2 = tx.subscribe();

    let events = vec![
        JarvisEvent::WakeWordDetected,
        JarvisEvent::SpeechRecognized {
            text: "play music".to_string(),
        },
        JarvisEvent::CommandExecuted {
            id: "play_music".to_string(),
            success: true,
        },
    ];

    for e in &events {
        tx.send(e.clone()).unwrap();
    }

    for _ in &events {
        rx1.recv().await.expect("rx1 must receive all events");
        rx2.recv().await.expect("rx2 must receive all events");
    }
}

/// All 64 events published at channel capacity must be received without drops.
#[tokio::test]
async fn test_event_bus_capacity_64_no_drops() {
    let (tx, mut rx) = broadcast::channel::<JarvisEvent>(CHAN_CAP);

    for i in 0..CHAN_CAP {
        tx.send(JarvisEvent::CommandExecuted {
            id: format!("cmd_{}", i),
            success: true,
        })
        .expect("send must succeed while there is one receiver");
    }

    for i in 0..CHAN_CAP {
        let event = rx.recv().await.expect("must receive event without drop");
        match event {
            JarvisEvent::CommandExecuted { id, success } => {
                assert_eq!(id, format!("cmd_{}", i));
                assert!(success);
            }
            other => panic!("unexpected event: {:?}", other),
        }
    }
}

/// SpeechRecognized payload must survive the channel round-trip intact.
#[tokio::test]
async fn test_speech_recognized_payload_roundtrip() {
    let (tx, mut rx) = broadcast::channel::<JarvisEvent>(CHAN_CAP);
    let text = "Джарвис, запусти ведьмака".to_string();

    tx.send(JarvisEvent::SpeechRecognized { text: text.clone() })
        .unwrap();

    match rx.recv().await.unwrap() {
        JarvisEvent::SpeechRecognized { text: received } => {
            assert_eq!(received, text, "text must survive channel round-trip");
        }
        other => panic!("wrong event: {:?}", other),
    }
}

/// CommandRecognized must carry both id and original utterance.
#[tokio::test]
async fn test_command_recognized_carries_id_and_utterance() {
    let (tx, mut rx) = broadcast::channel::<JarvisEvent>(CHAN_CAP);

    tx.send(JarvisEvent::CommandRecognized {
        id: "open_steam".to_string(),
        utterance: "launch steam".to_string(),
    })
    .unwrap();

    match rx.recv().await.unwrap() {
        JarvisEvent::CommandRecognized { id, utterance } => {
            assert_eq!(id, "open_steam");
            assert_eq!(utterance, "launch steam");
        }
        other => panic!("wrong event: {:?}", other),
    }
}

/// StateChanged must carry the correct AssistantState variant.
#[tokio::test]
async fn test_state_changed_carries_correct_state() {
    let (tx, mut rx) = broadcast::channel::<JarvisEvent>(CHAN_CAP);

    for state in [
        AssistantState::Listening,
        AssistantState::Processing,
        AssistantState::Responding,
        AssistantState::Idle,
    ] {
        tx.send(JarvisEvent::StateChanged {
            state: state.clone(),
        })
        .unwrap();

        match rx.recv().await.unwrap() {
            JarvisEvent::StateChanged { state: received } => {
                assert_eq!(
                    std::mem::discriminant(&received),
                    std::mem::discriminant(&state)
                );
            }
            other => panic!("wrong event: {:?}", other),
        }
    }
}

/// Publishing to a channel with no receivers must not panic.
#[test]
fn test_publish_to_channel_with_no_receivers_does_not_panic() {
    let (tx, rx) = broadcast::channel::<JarvisEvent>(CHAN_CAP);
    drop(rx);
    // SendError is expected — just must not panic
    let _ = tx.send(JarvisEvent::WakeWordDetected);
}
