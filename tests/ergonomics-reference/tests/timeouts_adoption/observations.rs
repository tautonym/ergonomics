use super::{adapted, original, Duration};

pub(super) type Values = [Duration; 8];

pub(super) const DEFAULT_VALUES: Values = [
    Duration::from_millis(500),
    Duration::from_secs(3),
    Duration::from_secs(15),
    Duration::from_secs(3),
    Duration::from_millis(100),
    Duration::from_secs(300),
    Duration::from_millis(25),
    Duration::from_secs(3),
];

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Connect,
    Handshake,
    Read,
    Write,
    Redial,
    ConfigurationReprobe,
    Poll,
    ShutdownGrace,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Constraint {
    NonZero,
    Maximum(Duration),
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Failure {
    pub(super) kind: Kind,
    pub(super) constraint: Constraint,
    pub(super) message: String,
    debug: String,
}

// These wrappers compile only while new(), io(), runtime(), and all flat
// getters retain their upstream const, by-value surface.
pub(super) const fn original_values(value: original::TransportTimeouts) -> Values {
    let value = original::TransportTimeouts::new(value.io(), value.runtime());
    [
        value.connect(),
        value.handshake(),
        value.read(),
        value.write(),
        value.redial(),
        value.configuration_reprobe(),
        value.poll(),
        value.shutdown_grace(),
    ]
}

pub(super) const fn adapted_values(value: adapted::TransportTimeouts) -> Values {
    let value = adapted::TransportTimeouts::new(value.io(), value.runtime());
    [
        value.connect(),
        value.handshake(),
        value.read(),
        value.write(),
        value.redial(),
        value.configuration_reprobe(),
        value.poll(),
        value.shutdown_grace(),
    ]
}

pub(super) fn original_io(value: original::TransportIoTimeouts) -> Values {
    original_values(original::TransportTimeouts::new(value, Default::default()))
}

pub(super) fn adapted_io(value: adapted::TransportIoTimeouts) -> Values {
    adapted_values(adapted::TransportTimeouts::new(value, Default::default()))
}

pub(super) fn original_runtime(value: original::TransportRuntimeTimeouts) -> Values {
    original_values(original::TransportTimeouts::new(Default::default(), value))
}

pub(super) fn adapted_runtime(value: adapted::TransportRuntimeTimeouts) -> Values {
    adapted_values(adapted::TransportTimeouts::new(Default::default(), value))
}

const fn original_error_parts(
    error: original::TransportTimeoutError,
) -> (original::TimeoutKind, original::TimeoutConstraint) {
    (error.kind(), error.constraint())
}

const fn adapted_error_parts(
    error: adapted::TransportTimeoutError,
) -> (adapted::TimeoutKind, adapted::TimeoutConstraint) {
    (error.kind(), error.constraint())
}

fn failure(error: impl std::error::Error, kind: Kind, constraint: Constraint) -> Failure {
    assert!(error.source().is_none());
    Failure {
        kind,
        constraint,
        message: error.to_string(),
        debug: format!("{error:?}"),
    }
}

pub(super) fn original_failure(error: original::TransportTimeoutError) -> Failure {
    let (kind, constraint) = original_error_parts(error);
    let kind = match kind {
        original::TimeoutKind::Connect => Kind::Connect,
        original::TimeoutKind::Handshake => Kind::Handshake,
        original::TimeoutKind::Read => Kind::Read,
        original::TimeoutKind::Write => Kind::Write,
        original::TimeoutKind::Redial => Kind::Redial,
        original::TimeoutKind::ConfigurationReprobe => Kind::ConfigurationReprobe,
        original::TimeoutKind::Poll => Kind::Poll,
        original::TimeoutKind::ShutdownGrace => Kind::ShutdownGrace,
        _ => panic!("the pinned TimeoutKind inventory changed"),
    };
    let constraint = match constraint {
        original::TimeoutConstraint::NonZero => Constraint::NonZero,
        original::TimeoutConstraint::Maximum(limit) => Constraint::Maximum(limit),
        _ => panic!("the pinned TimeoutConstraint inventory changed"),
    };
    failure(error, kind, constraint)
}

pub(super) fn adapted_failure(error: adapted::TransportTimeoutError) -> Failure {
    let (kind, constraint) = adapted_error_parts(error);
    let kind = match kind {
        adapted::TimeoutKind::Connect => Kind::Connect,
        adapted::TimeoutKind::Handshake => Kind::Handshake,
        adapted::TimeoutKind::Read => Kind::Read,
        adapted::TimeoutKind::Write => Kind::Write,
        adapted::TimeoutKind::Redial => Kind::Redial,
        adapted::TimeoutKind::ConfigurationReprobe => Kind::ConfigurationReprobe,
        adapted::TimeoutKind::Poll => Kind::Poll,
        adapted::TimeoutKind::ShutdownGrace => Kind::ShutdownGrace,
        _ => panic!("the adapted TimeoutKind inventory changed"),
    };
    let constraint = match constraint {
        adapted::TimeoutConstraint::NonZero => Constraint::NonZero,
        adapted::TimeoutConstraint::Maximum(limit) => Constraint::Maximum(limit),
        _ => panic!("the adapted TimeoutConstraint inventory changed"),
    };
    failure(error, kind, constraint)
}
