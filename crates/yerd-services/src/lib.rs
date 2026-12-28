//! Local database / cache service supervision and version management for Yerd.
//!
//! Installs prebuilt service binaries (from yerd's own hosted distribution, or
//! for `MongoDB`, `ClickHouse` and Elasticsearch straight from their own
//! upstream releases),
//! supervises one instance per engine via the shared `yerd-supervise` state
//! machine (under the database [`yerd_supervise::supervisor::SupervisorPolicy`]),
//! and reports their live state. Mirrors `yerd-php` in structure.
//!
//! The engines - **Redis (Valkey)**, `MySQL`, `MariaDB`, Postgres, `MongoDB`,
//! `ClickHouse`, Meilisearch, Elasticsearch, and the versitygw S3 gateway - are
//! implemented end-to-end (supervision, datadir init, config rendering, health
//! probing, and SQL database administration for the three SQL engines). Whether a
//! given engine/version installs depends only on whether a prebuilt build is
//! published in the hosted listing for the platform. `MongoDB` is the exception:
//! its versions and archives come from `MongoDB`'s downloads feed (see
//! [`mongodb`]), never the hosted listing, and `ClickHouse` comes from its
//! official GitHub Releases (see [`clickhouse`]), and Elasticsearch from
//! Elastic's own downloads (see [`elasticsearch`]).

#![forbid(unsafe_code)]

pub mod clickhouse;
pub mod client;
pub mod config_render;
pub mod credentials;
pub mod database;
pub mod elasticsearch;
pub mod error;
pub mod health;
pub mod manager;
pub mod mongodb;
pub mod port;
pub mod release;
pub mod s3;
pub mod service;
pub mod snapshot;
pub mod update;
pub mod version;

pub use client::{ClientDefaults, ClientTools, ConnectionPlan, ShimPlan};
pub use credentials::RootCredentials;
pub use database::{DbNameError, ExistingDbNameError, SourceFormatError};
pub use error::ServiceError;
pub use health::{
    ElasticsearchProbe, MeilisearchProbe, ReadinessProbe, RedisProbe, ServiceProbes,
    TcpConnectProbe, VersityGwProbe,
};
pub use manager::{ServiceManager, ServiceRunState, ServiceSnapshot};
pub use port::candidate_ports;
pub use release::{
    artifact_url, available_versions, current_os_arch, listing_url, platform_token,
    resolve_from_listing, Arch, Artifact, Os, LISTING_SCHEMA, SERVICES_BASE_URL,
};
pub use service::{
    ClickHouse, DatadirScope, Elasticsearch, LaunchContext, LaunchPlan, MariaDb, Meilisearch,
    MongoDb, Multiplicity, MySql, Postgres, ReadinessKind, Redis, ReleaseSource, Reverb,
    ServiceDefinition, ServiceKind, ServiceRegistry, SqlEngine, VersityGw, S3_REGION,
    VERSITYGW_HEALTH_PATH,
};
pub use snapshot::SnapshotError;
pub use update::{latest_patches, newer_patch, patch_line};
pub use version::{discover_installed, ServiceVersion};

// Compile-time `Send + 'static` guard for the production instantiation.
const _: () = {
    const fn assert_send_static<T: Send + 'static>() {}
    assert_send_static::<
        ServiceManager<
            yerd_supervise::TokioProcessSpawner,
            yerd_supervise::SystemClock,
            ServiceProbes,
        >,
    >();
};
