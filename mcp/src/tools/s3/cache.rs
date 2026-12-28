//! Purpose: Bounded-TTL cache of configured AWS `aws_sdk_s3::Client` instances
//! keyed by validated profile name and AWS configuration environment variables.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::num::NonZeroUsize;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[cfg(test)]
mod tests;
mod types;

pub use types::{AwsProfileName, CacheCapacity, CacheTtl};

const DEFAULT_CACHE_TTL: Duration = Duration::from_secs(300);
const DEFAULT_MAX_CACHED_CLIENTS: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct AwsEnvFingerprint([Option<OsString>; 4]);

impl AwsEnvFingerprint {
    fn capture() -> Self {
        Self([
            std::env::var_os("AWS_CONFIG_FILE"),
            std::env::var_os("AWS_SHARED_CREDENTIALS_FILE"),
            std::env::var_os("AWS_ENDPOINT_URL"),
            std::env::var_os("AWS_ENDPOINT_URL_S3"),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct CacheKey {
    profile: AwsProfileName,
    env: AwsEnvFingerprint,
}

impl CacheKey {
    fn for_profile(profile: &AwsProfileName) -> Self {
        Self {
            profile: profile.clone(),
            env: AwsEnvFingerprint::capture(),
        }
    }
}

#[derive(Clone)]
struct CachedClient {
    client: aws_sdk_s3::Client,
    created_at: Instant,
}

/// Thread-safe bounded TTL cache for per-profile S3 clients.
pub struct S3ClientCache {
    ttl: CacheTtl,
    capacity: CacheCapacity,
    entries: RwLock<BTreeMap<CacheKey, CachedClient>>,
}

impl fmt::Debug for S3ClientCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("S3ClientCache")
            .field("ttl_secs", &self.ttl.as_secs())
            .field("max_entries", &self.capacity.get())
            .finish_non_exhaustive()
    }
}

impl Default for S3ClientCache {
    fn default() -> Self {
        let cap = NonZeroUsize::new(DEFAULT_MAX_CACHED_CLIENTS).unwrap_or(NonZeroUsize::MIN);
        Self::with_limits(
            CacheTtl::from_duration(DEFAULT_CACHE_TTL),
            CacheCapacity::new(cap),
        )
    }
}

impl S3ClientCache {
    /// Construct a cache with explicit TTL and capacity policies.
    #[must_use]
    pub fn with_limits(ttl: CacheTtl, capacity: CacheCapacity) -> Self {
        Self {
            ttl,
            capacity,
            entries: RwLock::new(BTreeMap::new()),
        }
    }

    /// Return a cached `aws_sdk_s3::Client` for validated `profile` or build and store one.
    pub async fn get_or_create(&self, profile: &AwsProfileName) -> aws_sdk_s3::Client {
        let key = CacheKey::for_profile(profile);
        let now = Instant::now();
        if let Some(client) = self.lookup_fresh(&key, now).await {
            return client;
        }
        let client = super::build_s3_client(profile).await;
        self.store(key, client.clone(), now).await;
        client
    }

    async fn lookup_fresh(&self, key: &CacheKey, now: Instant) -> Option<aws_sdk_s3::Client> {
        let guard = self.entries.read().await;
        let entry = guard.get(key)?;
        let client = self
            .ttl
            .is_fresh(entry.created_at, now)
            .then(|| entry.client.clone());
        drop(guard);
        client
    }

    async fn store(&self, key: CacheKey, client: aws_sdk_s3::Client, now: Instant) {
        let mut guard = self.entries.write().await;
        let ttl = self.ttl;
        guard.retain(|_, entry| ttl.is_fresh(entry.created_at, now));
        let evict = (guard.len() >= self.capacity.get() && !guard.contains_key(&key))
            .then(|| {
                guard
                    .iter()
                    .min_by_key(|(_, entry)| entry.created_at)
                    .map(|(k, _)| k.clone())
            })
            .flatten();
        if let Some(oldest) = evict {
            guard.remove(&oldest);
        }
        guard.insert(
            key,
            CachedClient {
                client,
                created_at: now,
            },
        );
    }
}
