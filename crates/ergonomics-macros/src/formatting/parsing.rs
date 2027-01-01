use super::*;

pub(super) fn optional_format(
    attributes: &[Attribute],
    attribute_name: &str,
) -> syn::Result<Option<Format>> {
    let mut matching = attributes
        .iter()
        .filter(|attribute| attribute.path().is_ident(attribute_name));
    let Some(attribute) = matching.next() else {
        return Ok(None);
    };
    if let Some(duplicate) = matching.next() {
        let mut error = Error::new_spanned(
            duplicate,
            format!("use one #[{attribute_name}(...)] attribute per struct or enum variant"),
        );
        error.combine(Error::new_spanned(
            attribute,
            format!("the first #[{attribute_name}] is here"),
        ));
        return Err(error);
    }
    let parse = |input: ParseStream<'_>| {
        let format = if input.peek(LitStr) {
            Format::Template(input.parse()?)
        } else if input.peek(Ident::peek_any) {
            let name = input.call(Ident::parse_any)?;
            if name != "transparent" {
                return Err(Error::new(
                    name.span(),
                    "expected a format string or `transparent`",
                ));
            }
            Format::Transparent(name.span())
        } else {
            return Err(input.error("expected a format string or `transparent`"));
        };
        if input.peek(Token![,]) {
            input.parse::<Token![,]>()?;
        }
        if !input.is_empty() {
            return Err(input.error(
                "expected one format string or `transparent`; expressions are not supported",
            ));
        }
        Ok(format)
    };
    attribute.parse_args_with(parse).map(Some)
}

pub(super) fn required_format(
    attributes: &[Attribute],
    attribute_name: &str,
    location: &str,
    span: Span,
) -> syn::Result<Format> {
    optional_format(attributes, attribute_name)?.ok_or_else(|| {
        Error::new(
            span,
            format!(
                "add #[{attribute_name}(\"...\")] or #[{attribute_name}(transparent)] to this {location}"
            ),
        )
    })
}

pub(super) fn parse_template(
    literal: &LitStr,
    fields: &Fields,
    names: &mut Names,
) -> syn::Result<Template> {
    let source = literal.value();
    let mut output = String::with_capacity(source.len());
    let mut position = 0;
    let mut arguments = Vec::<Argument>::new();
    let mut argument_indices = HashMap::<(usize, bool), usize>::new();
    let mut requirements = Vec::new();
    let mut required = HashSet::new();
    while position < source.len() {
        let rest = &source[position..];
        if rest.starts_with("{{") || rest.starts_with("}}") {
            output.push_str(&rest[..2]);
            position += 2;
        } else if rest.starts_with('{') {
            let end = capture_end(rest, literal.span())?;
            let capture = &rest[1..end];
            let (field_name, specification) = capture
                .split_once(':')
                .map_or((capture, None), |(field, spec)| (field, Some(spec)));
            // Rust's format grammar permits whitespace immediately before the
            // closing brace. No expression syntax or ambient capture is added.
            let field_name = field_name.trim_end();
            let field = resolve_field(field_name, fields, literal.span())?;
            let format_trait = formatting_trait(specification.unwrap_or(""), literal.span())?;
            if required.insert((field, format_trait)) {
                requirements.push((field, format_trait));
            }
            let pointer = format_trait == FormatTrait::Pointer;
            let argument = if let Some(index) = argument_indices.get(&(field, pointer)) {
                &arguments[*index]
            } else {
                let index = arguments.len();
                argument_indices.insert((field, pointer), index);
                arguments.push(Argument {
                    field,
                    name: names.fresh("__ergonomics_argument"),
                    pointer,
                });
                &arguments[index]
            };
            output.push('{');
            output.push_str(&argument.name.to_string());
            if let Some(specification) = specification {
                output.push(':');
                // Preserve all literal flags and widths. The Rust formatter
                // remains the authority for syntax such as invalid type flags.
                output.push_str(specification);
            }
            output.push('}');
            position += end + 1;
        } else if rest.starts_with('}') {
            return Err(Error::new(
                literal.span(),
                "unmatched `}` in format string; escape it as `}}`",
            ));
        } else {
            let character = rest.chars().next().expect("nonempty remainder");
            output.push(character);
            position += character.len_utf8();
        }
    }
    Ok(Template {
        literal: LitStr::new(&output, literal.span()),
        arguments,
        requirements,
    })
}

/// A brace is allowed as the literal fill character immediately before an
/// alignment flag. After that prefix, braces delimit the capture as usual.
pub(super) fn capture_end(source: &str, span: Span) -> syn::Result<usize> {
    let mut position = 1;
    let mut in_specification = false;
    while position < source.len() {
        let remainder = &source[position..];
        let character = remainder.chars().next().expect("nonempty remainder");
        match character {
            '}' => return Ok(position),
            '{' => {
                return Err(Error::new(
                    span,
                    "nested braces are not supported in format captures",
                ));
            }
            ':' if !in_specification => {
                in_specification = true;
                position += 1;
                position += alignment_prefix_len(&source[position..]);
                continue;
            }
            _ => {}
        }
        position += character.len_utf8();
    }
    Err(Error::new(span, "unclosed `{` in format string"))
}

pub(super) fn alignment_prefix_len(specification: &str) -> usize {
    let mut characters = specification.char_indices();
    let first = characters.next();
    let second = characters.next();
    let is_alignment = |character| matches!(character, '<' | '>' | '^');
    if let Some((index, character)) = second.filter(|(_, character)| is_alignment(*character)) {
        index + character.len_utf8()
    } else if let Some((_, character)) = first.filter(|(_, character)| is_alignment(*character)) {
        character.len_utf8()
    } else {
        0
    }
}

pub(super) fn resolve_field(capture: &str, fields: &Fields, span: Span) -> syn::Result<usize> {
    if capture.is_empty() {
        return Err(Error::new(
            span,
            "implicit format captures are not supported; name a field or use an explicit tuple index",
        ));
    }
    if let Some(unraw) = capture.strip_prefix("r#") {
        return Err(Error::new(
            span,
            format!("use the unraw field name `{{{unraw}}}` in the format string"),
        ));
    }
    if capture.bytes().all(|character| character.is_ascii_digit()) {
        let index = capture
            .parse::<usize>()
            .map_err(|_| Error::new(span, "format tuple index is too large"))?;
        if matches!(fields, Fields::Unnamed(_)) && index < fields.len() {
            return Ok(index);
        }
        if matches!(fields, Fields::Unnamed(_)) {
            return Err(Error::new(
                span,
                format!(
                    "format string refers to tuple index {index}, but this value has {} field(s)",
                    fields.len()
                ),
            ));
        }
        return Err(Error::new(
            span,
            "numeric format captures require tuple fields",
        ));
    }
    if Ident::parse_any.parse_str(capture).is_err() {
        return Err(Error::new(
            span,
            "format captures must name a field or use an explicit tuple index; expressions are not supported",
        ));
    }
    if let Fields::Named(named) = fields {
        if let Some(index) = named
            .named
            .iter()
            .position(|field| field.ident.as_ref().expect("named field").unraw() == capture)
        {
            return Ok(index);
        }
    }
    Err(Error::new(
        span,
        format!("format string refers to unknown field `{capture}`"),
    ))
}

pub(super) fn formatting_trait(specification: &str, span: Span) -> syn::Result<FormatTrait> {
    let specification = specification.trim_end();
    // '*' and '$' are valid *literal fill characters*. Only their uses
    // after the optional fill/alignment prefix can be dynamic counts.
    let remainder = &specification[alignment_prefix_len(specification)..];
    if remainder.contains('$') || remainder.contains('*') {
        return Err(Error::new(
            span,
            "dynamic width and precision are not supported; use literal counts",
        ));
    }
    Ok(match specification.chars().last() {
        Some('?') => FormatTrait::Debug,
        Some('b') => FormatTrait::Binary,
        Some('o') => FormatTrait::Octal,
        Some('x') => FormatTrait::LowerHex,
        Some('X') => FormatTrait::UpperHex,
        Some('p') => FormatTrait::Pointer,
        Some('e') => FormatTrait::LowerExp,
        Some('E') => FormatTrait::UpperExp,
        _ => FormatTrait::Display,
    })
}
