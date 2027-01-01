use super::*;

#[test]
fn enum_primitive_representations_keep_their_signedness_and_width() {
    for repr in [
        "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize",
    ] {
        for selected in TRAITS {
            let file = expansion(
                &format!("#[repr(C, {repr})] enum Code {{ A = 2, B = 1 }}"),
                selected,
            );
            let body = body(&file);
            assert!(body.contains(&format!(
                "< :: core :: primitive :: {repr} as :: core :: cmp :: Ord > :: cmp"
            )));
            assert_eq!(
                body.matches(&format!("[:: core :: primitive :: {repr} ; 1]"))
                    .count(),
                4
            );
        }
    }
    for source in ["enum Code { A, B }", "#[repr(C)] enum Code { A = -3, B }"] {
        let file = expansion(source, OrderingTrait::Ord);
        assert!(body(&file)
            .contains("< :: core :: primitive :: isize as :: core :: cmp :: Ord > :: cmp"));
    }
}

#[test]
fn explicit_constants_are_replayed_in_typed_inline_const_and_reset_offsets() {
    let input: DeriveInput =
        syn::parse_str("#[repr(i16)] enum Code { A = (Self::BASE + 3), B, C, D = other::BASE, E }")
            .unwrap();
    let Data::Enum(data) = &input.data else {
        unreachable!()
    };
    let repr = discriminant_type(&input.attrs).unwrap();
    let values = discriminant_values(data, &repr, &mut Names::new(&input));
    let strings = values.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(strings.len(), 5);
    for value in &strings {
        assert!(value.starts_with("const { let ["));
        assert!(value.contains("[:: core :: primitive :: i16 ; 1] = ["));
    }
    assert!(strings[0].contains("[(Self :: BASE + 3)]"));
    assert!(!strings[0].contains("wrapping_add"));
    assert!(strings[1].contains("1u128 as :: core :: primitive :: i16"));
    assert!(strings[2].contains("2u128 as :: core :: primitive :: i16"));
    assert!(strings[3].contains("[other :: BASE]"));
    assert!(!strings[3].contains("wrapping_add"));
    assert!(strings[4].contains("[other :: BASE]"));
    assert!(strings[4].contains("1u128 as :: core :: primitive :: i16"));
}

#[test]
fn offset_literals_do_not_assume_they_fit_the_signed_representation() {
    let variants = (0..256)
        .map(|index| {
            if index == 0 {
                "V0 = -128".into()
            } else {
                format!("V{index}")
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    let input: DeriveInput =
        syn::parse_str(&format!("#[repr(i8)] enum Code {{ {variants} }}")).unwrap();
    let Data::Enum(data) = &input.data else {
        unreachable!()
    };
    let repr = discriminant_type(&input.attrs).unwrap();
    let values = discriminant_values(data, &repr, &mut Names::new(&input));
    let last = values.last().unwrap().to_string();
    assert!(last.contains("[- 128]"));
    assert!(last.contains("255u128 as :: core :: primitive :: i8"));
    assert!(last.contains("wrapping_add"));
    assert!(!last.contains("255i8"));
}
