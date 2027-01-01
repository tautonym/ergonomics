use super::*;

#[test]
fn project_accepts_authored_paths_and_either_option_order() {
    for helper in [
        "project = Self::project",
        "project = crate::project::<T>",
        "project = <Self as Project>::project",
        "project = Self::project, method = poll_inner",
        "method = poll_inner, project = Self::project,",
    ] {
        let source =
            format!("impl Owner {{ #[delegate({helper})] fn poll(self: Pin<&mut Self>); }}");
        let output = method(&source);
        assert!(output.attrs.is_empty());
        let expected = if helper.contains("method") {
            ".poll_inner()"
        } else {
            ".poll()"
        };
        assert!(compact(output.block).ends_with(&format!("{expected}}}")));
    }
}

#[test]
fn project_rejects_expressions_strings_and_calls() {
    for value in [
        "\"Self::project\"",
        "|owner| owner.project()",
        "Self::project()",
        "(Self::project)",
        "Self::project + other",
        "self.project",
        "{ Self::project }",
    ] {
        rejected(
            "to = inner",
            &format!(
                "impl Owner {{ #[delegate(project = {value})] fn poll(self: Pin<&mut Self>); }}"
            ),
            "project requires a function path",
        );
    }
}

#[test]
fn helper_keys_and_attributes_cannot_repeat() {
    for (helper, expected) in [
        (
            "project = first, project = second",
            "duplicate delegate `project`",
        ),
        (
            "method = first, method = second",
            "duplicate delegate `method`",
        ),
        ("", "method helper requires"),
        (
            "project = path, to = other",
            "unknown delegate method option",
        ),
    ] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ #[delegate({helper})] fn poll(self: Pin<&mut Self>); }}"),
            expected,
        );
    }
    for helpers in [
        "#[delegate(project = first)] #[delegate(project = second)]",
        "#[delegate(project = first)] #[delegate(method = poll_inner)]",
        "#[delegate(method = poll_inner)] #[delegate(project = first)]",
    ] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ {helpers} fn poll(self: Pin<&mut Self>); }}"),
            "use one #[delegate(...)] helper per method",
        );
    }
}

#[test]
fn projection_helper_belongs_only_to_selected_methods() {
    for source in [
        "impl Owner { #[delegate(project = project)] fn local(&self) {} fn run(&self); }",
        "impl Owner { #[delegate(project = project)] const VALUE: u8 = 1; fn run(&self); }",
        "impl Trait for Owner { #[delegate(project = project)] type Item = u8; fn run(&self); }",
        "impl Owner { fn run<#[delegate(project = project)] T>(&self); }",
        "impl Owner { fn run(#[delegate(project = project)] self: Pin<&Self>); }",
    ] {
        rejected("to = inner", source, "only on a signature-only method");
    }
}
