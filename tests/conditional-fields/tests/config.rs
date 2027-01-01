use ergonomics_conditional_fixture::config::{Codec, Config, ConfigError, ConfigPatch};

#[test]
fn defaults_and_builder_share_the_selected_policy() {
    let defaults = Config::default();
    let built = Config::builder().build();
    assert_eq!(built.workers(), defaults.workers());
    #[cfg(feature = "compression")]
    assert_eq!(built.workers(), 8);
    #[cfg(not(feature = "compression"))]
    assert_eq!(built.workers(), 4);
    assert_eq!(built.validate(), Ok(()));
}

#[test]
fn checked_setters_keep_the_authored_validation_boundary() {
    let updated = Config::default().with_workers(12).unwrap();
    assert_eq!(updated.workers(), 12);
    assert_eq!(Config::default().with_workers(0).unwrap_err(), ConfigError);
}

#[test]
fn rejected_patches_return_the_original_and_candidate() {
    let original = Config::builder().workers(6).build();
    let rejection = ConfigPatch::new()
        .workers(0)
        .try_apply(original)
        .unwrap_err();
    let (original, patch, error) = rejection.into_parts();
    assert_eq!(original.workers(), 6);
    assert_eq!(error, ConfigError);
    let retried = patch.workers(9).try_apply(original).unwrap();
    assert_eq!(retried.workers(), 9);
}

#[test]
fn selected_fields_have_matching_generated_methods() {
    let mut config = Config::default();
    config = ConfigPatch::new().workers(7).try_apply(config).unwrap();
    #[cfg(feature = "telemetry")]
    {
        assert_eq!(config.sample_limit(), 16);
        config = config.with_sample_limit(32);
        config = ConfigPatch::new()
            .sample_limit(64)
            .try_apply(config)
            .unwrap();
        assert_eq!(config.sample_limit(), 64);
    }
    #[cfg(feature = "compression")]
    {
        assert_eq!(config.codec(), Codec::Plain);
        config = config.with_codec(Codec::Compact);
        config = ConfigPatch::new()
            .codec(Codec::Plain)
            .try_apply(config)
            .unwrap();
        assert_eq!(config.codec(), Codec::Plain);
    }
    assert_eq!(config.workers(), 7);
    let output = format!("{config:?}");
    assert!(output.contains("workers: 7"));
    #[cfg(not(feature = "telemetry"))]
    assert!(!output.contains("sample_limit"));
    #[cfg(not(feature = "compression"))]
    assert!(!output.contains("codec"));
}

#[test]
fn the_catalog_contains_only_selected_variants_with_dense_indices() {
    #[cfg(feature = "compression")]
    assert_eq!(Codec::COUNT, 2);
    #[cfg(not(feature = "compression"))]
    assert_eq!(Codec::COUNT, 1);
    for (index, codec) in Codec::ALL.into_iter().enumerate() {
        assert_eq!(codec.index(), index);
        assert_eq!(Codec::from_index(index), Some(codec));
    }
    assert_eq!(Codec::Plain.as_str(), "plain");
    assert_eq!(Codec::from_index(Codec::COUNT), None);
}

#[test]
fn construction_keeps_validation_explicit() {
    let candidate = Config::builder().workers(0).build();
    assert_eq!(candidate.workers(), 0);
    assert_eq!(candidate.validate(), Err(ConfigError));
    assert_eq!(candidate.with_workers(3).unwrap().validate(), Ok(()));
}
