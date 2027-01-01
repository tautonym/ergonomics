mod owner {
    #[derive(ergonomics::Access)]
    pub struct Record(
        #[get(name = text, deref, vis = pub(crate))]
        #[into(name = take, vis = pub(self))]
        String,
        #[get(copy, name = count, vis = pub(super))] u8,
    );

    pub fn make() -> Record {
        Record("private storage".into(), 3)
    }

    pub fn extract(record: Record) -> String {
        record.take()
    }

    pub mod nested {
        #[derive(ergonomics::Access)]
        pub struct Scoped(#[get(copy, name = value, vis = pub(in super::super))] u8);

        pub fn make() -> Scoped {
            Scoped(9)
        }
    }
}

#[test]
fn getters_and_projections_select_visibility_independently() {
    let record = owner::make();
    assert_eq!(record.text(), "private storage");
    assert_eq!(record.count(), 3);
    assert_eq!(owner::extract(record), "private storage");
}

#[test]
fn restricted_visibility_paths_resolve_in_the_declaration_module() {
    assert_eq!(owner::nested::make().value(), 9);
}
