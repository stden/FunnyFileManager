//! Purpose: Verify S3 client caching hits, TTL expiration, max capacity, and profile validation.

use super::*;
use crate::tools::s3::tests::fixture::{self, Fixture};

#[test]
fn profile_names_ttl_and_capacity_validate_domain_invariants() {
    assert!(AwsProfileName::parse("").is_err());
    assert!(AwsProfileName::parse("../bad").is_err());
    let valid = AwsProfileName::parse("fixture").unwrap();
    assert_eq!(valid.to_string(), "fixture");
    assert_eq!(CacheTtl::from_duration(Duration::ZERO), CacheTtl::Disabled);
    assert_eq!(
        CacheTtl::from_duration(Duration::from_secs(10)),
        CacheTtl::Bounded(Duration::from_secs(10))
    );
    let two = CacheCapacity::new(NonZeroUsize::new(2).unwrap());
    assert_eq!(two.get(), 2);
}

#[test]
fn cache_reuses_client_for_same_profile_and_evicts_past_ttl_or_cap() {
    fixture::run(async {
        let _fixture = Fixture::new(Vec::new());
        let two = CacheCapacity::new(NonZeroUsize::new(2).unwrap());
        let cache = S3ClientCache::with_limits(CacheTtl::Bounded(Duration::from_secs(60)), two);
        assert!(format!("{cache:?}").contains("max_entries: 2"));
        let p1 = AwsProfileName::parse("fixture").unwrap();
        let p2 = AwsProfileName::parse("profile-two").unwrap();
        let p3 = AwsProfileName::parse("profile-three").unwrap();
        let first = cache.get_or_create(&p1).await;
        let second = cache.get_or_create(&p1).await;
        assert!(first.config().region().is_some());
        assert!(second.config().region().is_some());
        assert_eq!(cache.entries.read().await.len(), 1);

        let _c2 = cache.get_or_create(&p2).await;
        let _c3 = cache.get_or_create(&p3).await;
        assert_eq!(cache.entries.read().await.len(), 2);

        let four = CacheCapacity::new(NonZeroUsize::new(4).unwrap());
        let zero_ttl = S3ClientCache::with_limits(CacheTtl::Disabled, four);
        assert!(format!("{zero_ttl:?}").contains("ttl_secs: 0"));
        let _c = zero_ttl.get_or_create(&p1).await;
        assert!(zero_ttl
            .lookup_fresh(&CacheKey::for_profile(&p1), Instant::now())
            .await
            .is_none());
    });
}
