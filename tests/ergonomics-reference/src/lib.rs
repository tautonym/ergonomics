//! Executable reference modules that compose the public ergonomics APIs.
//!
//! Each module keeps validation and state transitions in ordinary Rust while
//! using focused generation for construction, views, values, and diagnostics.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub mod adoption;
pub mod async_delivery;
pub mod async_extensions;
pub mod batch_dispatch;
pub mod checked_config;
pub mod command_plan;
pub mod component_groups;
pub mod configuration_pairs;
pub mod consumer;
pub mod consumer_registry;
pub mod decision_protocol;
pub mod diagnostic_client;
pub mod diagnostic_config;
pub mod diagnostic_notifications;
pub mod diagnostic_registry;
pub mod diagnostic_snapshot;
pub mod error_boundary;
pub mod generic_delivery;
pub mod lifecycle_handle;
pub mod listener_registry;
pub mod mapped_operations;
pub mod metric_catalog;
pub mod opaque_queries;
pub mod optional_views;
pub mod parsed_batch;
pub mod pinned_task;
pub mod pool_limits;
pub mod predicate_limits;
pub mod reconfiguration;
pub mod route_table;
pub mod secret;
pub mod state_machine;
pub mod transport;
pub mod validated_batch;
pub mod work_batch;
pub mod worker_config;
